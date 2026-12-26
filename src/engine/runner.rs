use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cpui::Waker;

use crate::engine::guard::HeldInputGuard;
use crate::model::action::Action;
use crate::model::profile::{AppMode, Profile, StopCondition};
use crate::model::runtime::{EngineCommand, SharedRuntime, UiEvent};
use crate::win32::input::{InputBackend, Win32InputBackend};

/// 计算带随机抖动的等待时长（单位：毫秒），范围落在 `[base - jitter, base + jitter]` 且不小于 0。
pub fn compute_jittered_ms(base_ms: u64, jitter_ms: u64) -> u64 {
    if jitter_ms == 0 {
        return base_ms;
    }
    let low = base_ms.saturating_sub(jitter_ms);
    let high = base_ms.saturating_add(jitter_ms);
    fastrand::u64(low..=high)
}

#[derive(Default)]
struct StopFlag {
    stopped: bool,
    reason: Option<String>,
}

/// 可毫秒级唤醒中断的停止信号。
#[derive(Clone, Default)]
struct StopSignal {
    inner: Arc<(Mutex<StopFlag>, Condvar)>,
}

impl StopSignal {
    fn reset(&self) {
        let (lock, _) = &*self.inner;
        if let Ok(mut flag) = lock.lock() {
            flag.stopped = false;
            flag.reason = None;
        }
    }

    fn trigger(&self, reason: String) {
        let (lock, cvar) = &*self.inner;
        if let Ok(mut flag) = lock.lock() {
            flag.stopped = true;
            if flag.reason.is_none() {
                flag.reason = Some(reason);
            }
            cvar.notify_all();
        }
    }

    fn is_stopped(&self) -> bool {
        let (lock, _) = &*self.inner;
        lock.lock().map(|f| f.stopped).unwrap_or(true)
    }

    fn take_reason(&self) -> Option<String> {
        let (lock, _) = &*self.inner;
        lock.lock().ok().and_then(|mut f| f.reason.take())
    }

    /// 等待指定时长，若期间收到停止信号或超过 `deadline` 则立即返回 `false`。
    fn wait_interruptible(&self, duration: Duration, deadline: Option<Instant>) -> bool {
        let effective = match deadline {
            Some(dl) => {
                let now = Instant::now();
                if now >= dl {
                    return false;
                }
                duration.min(dl.saturating_duration_since(now))
            }
            None => duration,
        };
        if effective.is_zero() {
            return !self.is_stopped();
        }
        let target = Instant::now() + effective;
        let (lock, cvar) = &*self.inner;
        let Ok(mut flag) = lock.lock() else {
            return false;
        };
        while !flag.stopped {
            let now = Instant::now();
            if now >= target {
                break;
            }
            let remaining = target.saturating_duration_since(now);
            let Ok((guard, _)) = cvar.wait_timeout(flag, remaining) else {
                return false;
            };
            flag = guard;
        }
        if flag.stopped {
            return false;
        }
        if let Some(dl) = deadline
            && Instant::now() >= dl
        {
            return false;
        }
        true
    }
}

/// 后台执行引擎控制器。
pub struct EngineHandle {
    tx: Sender<EngineCommand>,
    stop_signal: StopSignal,
}

impl EngineHandle {
    pub fn spawn(
        runtime: Arc<SharedRuntime>,
        ui_events: Sender<UiEvent>,
        waker: Arc<Mutex<Option<Waker>>>,
    ) -> Self {
        Self::spawn_with_backend(Arc::new(Win32InputBackend), runtime, ui_events, waker)
    }

    pub fn spawn_with_backend<B: InputBackend + 'static>(
        backend: Arc<B>,
        runtime: Arc<SharedRuntime>,
        ui_events: Sender<UiEvent>,
        waker: Arc<Mutex<Option<Waker>>>,
    ) -> Self {
        let (tx, rx) = channel::<EngineCommand>();
        let stop_signal = StopSignal::default();
        let stop_clone = stop_signal.clone();

        thread::Builder::new()
            .name("autoclicker-engine".to_owned())
            .spawn(move || {
                engine_thread_main(backend.as_ref(), rx, stop_clone, runtime, ui_events, waker);
            })
            .expect("failed to spawn engine thread");

        Self { tx, stop_signal }
    }

    pub fn start(&self, profile: Profile) {
        self.stop_signal.reset();
        let _ = self.tx.send(EngineCommand::Start(profile));
    }

    pub fn stop(&self, reason: impl Into<String>) {
        self.stop_signal.trigger(reason.into());
        let _ = self.tx.send(EngineCommand::Stop);
    }

    pub fn shutdown(&self) {
        self.stop_signal.trigger("应用退出".to_owned());
        let _ = self.tx.send(EngineCommand::Shutdown);
    }
}

fn wake_ui(waker: &Arc<Mutex<Option<Waker>>>) {
    if let Ok(guard) = waker.lock()
        && let Some(w) = guard.as_ref()
    {
        w.wake();
    }
}

fn engine_thread_main(
    backend: &dyn InputBackend,
    rx: Receiver<EngineCommand>,
    stop_signal: StopSignal,
    runtime: Arc<SharedRuntime>,
    ui_events: Sender<UiEvent>,
    waker: Arc<Mutex<Option<Waker>>>,
) {
    while let Ok(cmd) = rx.recv() {
        match cmd {
            EngineCommand::Start(profile) => {
                // 清空队列中残留的旧 Stop，保证本次启动干净。
                while let Ok(pending) = rx.try_recv() {
                    if matches!(pending, EngineCommand::Shutdown) {
                        return;
                    }
                }
                if stop_signal.is_stopped() {
                    continue;
                }
                run_profile(
                    backend,
                    &profile,
                    &stop_signal,
                    &runtime,
                    &ui_events,
                    &waker,
                );
            }
            EngineCommand::Stop => {}
            EngineCommand::Shutdown => break,
        }
    }
}

fn run_profile(
    backend: &dyn InputBackend,
    profile: &Profile,
    stop_signal: &StopSignal,
    runtime: &SharedRuntime,
    ui_events: &Sender<UiEvent>,
    waker: &Arc<Mutex<Option<Waker>>>,
) {
    // 校验宏模式至少包含一个已启用步骤。
    if profile.mode == AppMode::Macro && !profile.macro_steps.iter().any(|s| s.enabled) {
        let _ = ui_events.send(UiEvent::EngineError {
            message: "宏序列中没有已启用的步骤，无法启动".to_owned(),
        });
        wake_ui(waker);
        return;
    }

    runtime.cycle_count.store(0, Ordering::Relaxed);
    runtime.action_count.store(0, Ordering::Relaxed);
    runtime
        .current_step_index
        .store(u64::MAX, Ordering::Relaxed);
    if let Ok(mut started) = runtime.started_at.lock() {
        *started = Some(Instant::now());
    }
    runtime.running.store(true, Ordering::Release);
    wake_ui(waker);

    let deadline = match profile.stop_condition {
        StopCondition::MaxDurationSecs(secs) => Some(Instant::now() + Duration::from_secs(secs)),
        _ => None,
    };
    let max_cycles = match profile.stop_condition {
        StopCondition::MaxCount(count) => Some(count.max(1)),
        _ => None,
    };

    let mut last_ui_wake = Instant::now();
    let maybe_wake_ui = |last_wake: &mut Instant| {
        if last_wake.elapsed() >= Duration::from_millis(50) {
            *last_wake = Instant::now();
            wake_ui(waker);
        }
    };

    let finish_reason: String;
    {
        let mut guard = HeldInputGuard::new(backend);
        let mut cycles: u64 = 0;

        'outer: loop {
            if stop_signal.is_stopped() {
                finish_reason = stop_signal
                    .take_reason()
                    .unwrap_or_else(|| "已手动停止".to_owned());
                break;
            }
            if let Some(dl) = deadline
                && Instant::now() >= dl
            {
                finish_reason = "已达到设定运行时长".to_owned();
                break;
            }
            if let Some(limit) = max_cycles
                && cycles >= limit
            {
                finish_reason = format!("已完成预设 {limit} 次循环");
                break;
            }

            match profile.mode {
                AppMode::Quick => {
                    runtime
                        .current_step_index
                        .store(u64::MAX, Ordering::Relaxed);
                    let exec_res = match &profile.quick.action {
                        Action::Delay { ms, jitter_ms } => {
                            let wait_ms = compute_jittered_ms(*ms, *jitter_ms);
                            if !stop_signal
                                .wait_interruptible(Duration::from_millis(wait_ms), deadline)
                            {
                                finish_reason = stop_signal
                                    .take_reason()
                                    .unwrap_or_else(|| "已达到设定运行时长".to_owned());
                                break 'outer;
                            }
                            Ok(())
                        }
                        action => guard.execute_non_delay(action),
                    };

                    if let Err(err) = exec_res {
                        finish_reason = format!("执行出错: {err}");
                        let _ = ui_events.send(UiEvent::EngineError { message: err });
                        break 'outer;
                    }

                    cycles += 1;
                    runtime.cycle_count.store(cycles, Ordering::Relaxed);
                    runtime.action_count.fetch_add(1, Ordering::Relaxed);
                    maybe_wake_ui(&mut last_ui_wake);

                    if let Some(limit) = max_cycles
                        && cycles >= limit
                    {
                        finish_reason = format!("已完成预设 {limit} 次连点");
                        break 'outer;
                    }

                    let wait_ms =
                        compute_jittered_ms(profile.quick.interval_ms, profile.quick.jitter_ms);
                    if !stop_signal.wait_interruptible(Duration::from_millis(wait_ms), deadline) {
                        finish_reason = stop_signal
                            .take_reason()
                            .unwrap_or_else(|| "已达到设定运行时长".to_owned());
                        break 'outer;
                    }
                }
                AppMode::Macro => {
                    for (idx, step) in profile.macro_steps.iter().enumerate() {
                        if !step.enabled {
                            continue;
                        }
                        runtime
                            .current_step_index
                            .store(idx as u64, Ordering::Relaxed);
                        maybe_wake_ui(&mut last_ui_wake);

                        let repeats = step.repeat.max(1);
                        for rep in 0..repeats {
                            if stop_signal.is_stopped() {
                                finish_reason = stop_signal
                                    .take_reason()
                                    .unwrap_or_else(|| "已手动停止".to_owned());
                                break 'outer;
                            }
                            if let Some(dl) = deadline
                                && Instant::now() >= dl
                            {
                                finish_reason = "已达到设定运行时长".to_owned();
                                break 'outer;
                            }

                            match &step.action {
                                Action::Delay { ms, jitter_ms } => {
                                    let wait_ms = compute_jittered_ms(*ms, *jitter_ms);
                                    if !stop_signal.wait_interruptible(
                                        Duration::from_millis(wait_ms),
                                        deadline,
                                    ) {
                                        finish_reason = stop_signal
                                            .take_reason()
                                            .unwrap_or_else(|| "已达到设定运行时长".to_owned());
                                        break 'outer;
                                    }
                                }
                                action => {
                                    if let Err(err) = guard.execute_non_delay(action) {
                                        finish_reason = format!("步骤 #{} 出错: {err}", idx + 1);
                                        let _ =
                                            ui_events.send(UiEvent::EngineError { message: err });
                                        break 'outer;
                                    }
                                }
                            }
                            runtime.action_count.fetch_add(1, Ordering::Relaxed);
                            maybe_wake_ui(&mut last_ui_wake);

                            // 单步后置延时（重复执行间及步骤结尾均生效）
                            let has_delay = step.delay_after_ms > 0 || step.jitter_after_ms > 0;
                            if has_delay && (rep + 1 < repeats || step.delay_after_ms > 0) {
                                let wait_ms =
                                    compute_jittered_ms(step.delay_after_ms, step.jitter_after_ms);
                                if !stop_signal
                                    .wait_interruptible(Duration::from_millis(wait_ms), deadline)
                                {
                                    finish_reason = stop_signal
                                        .take_reason()
                                        .unwrap_or_else(|| "已达到设定运行时长".to_owned());
                                    break 'outer;
                                }
                            }
                        }
                    }

                    cycles += 1;
                    runtime.cycle_count.store(cycles, Ordering::Relaxed);
                    maybe_wake_ui(&mut last_ui_wake);

                    if let Some(limit) = max_cycles
                        && cycles >= limit
                    {
                        finish_reason = format!("已完成预设 {limit} 轮宏循环");
                        break 'outer;
                    }

                    let loop_wait = compute_jittered_ms(
                        profile.macro_loop_delay_ms,
                        profile.macro_loop_jitter_ms,
                    );
                    if loop_wait > 0
                        && !stop_signal
                            .wait_interruptible(Duration::from_millis(loop_wait), deadline)
                    {
                        finish_reason = stop_signal
                            .take_reason()
                            .unwrap_or_else(|| "已达到设定运行时长".to_owned());
                        break 'outer;
                    }
                }
            }
        }
        // `guard` 在此处 drop，自动释放所有尚未抬起的鼠标与键盘键位。
    }

    runtime.running.store(false, Ordering::Release);
    runtime
        .current_step_index
        .store(u64::MAX, Ordering::Relaxed);
    if let Ok(mut started) = runtime.started_at.lock() {
        *started = None;
    }
    if let Ok(mut last) = runtime.last_stop_reason.lock() {
        *last = Some(finish_reason.clone());
    }
    let _ = ui_events.send(UiEvent::EngineStopped {
        reason: finish_reason,
    });
    wake_ui(waker);
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;

    use super::*;
    use crate::model::action::MouseButton;
    use crate::model::key::VirtualKey;
    use crate::model::profile::MacroStep;

    #[derive(Default)]
    struct CountingBackend {
        clicks: AtomicUsize,
        key_downs: AtomicUsize,
        key_ups: AtomicUsize,
    }

    impl InputBackend for CountingBackend {
        fn move_mouse(&self, _x: i32, _y: i32) -> Result<(), String> {
            Ok(())
        }
        fn mouse_down(&self, _button: MouseButton) -> Result<(), String> {
            Ok(())
        }
        fn mouse_up(&self, _button: MouseButton) -> Result<(), String> {
            self.clicks.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
        fn mouse_wheel(&self, _delta: i32) -> Result<(), String> {
            Ok(())
        }
        fn key_down(&self, _key: VirtualKey) -> Result<(), String> {
            self.key_downs.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
        fn key_up(&self, _key: VirtualKey) -> Result<(), String> {
            self.key_ups.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
        fn type_unicode_text(&self, _text: &str) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn quick_mode_stops_at_max_count() {
        let backend = Arc::new(CountingBackend::default());
        let runtime = SharedRuntime::new();
        let (tx, rx) = channel();
        let waker = Arc::new(Mutex::new(None));
        let engine =
            EngineHandle::spawn_with_backend(Arc::clone(&backend), Arc::clone(&runtime), tx, waker);

        let mut profile = Profile::default_profile();
        profile.mode = AppMode::Quick;
        profile.stop_condition = StopCondition::MaxCount(5);
        profile.quick.interval_ms = 1;

        engine.start(profile);
        let event = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("should finish");
        assert!(matches!(event, UiEvent::EngineStopped { .. }));
        assert_eq!(backend.clicks.load(Ordering::Relaxed), 5);
        assert_eq!(runtime.cycle_count.load(Ordering::Relaxed), 5);

        engine.shutdown();
    }

    #[test]
    fn stop_interrupts_long_delay_and_releases_held_keys() {
        let backend = Arc::new(CountingBackend::default());
        let runtime = SharedRuntime::new();
        let (tx, rx) = channel();
        let waker = Arc::new(Mutex::new(None));
        let engine =
            EngineHandle::spawn_with_backend(Arc::clone(&backend), Arc::clone(&runtime), tx, waker);

        let mut profile = Profile::default_profile();
        profile.mode = AppMode::Macro;
        profile.stop_condition = StopCondition::Infinite;
        profile.macro_steps = vec![
            MacroStep {
                id: 1,
                enabled: true,
                label: "按住 W".to_owned(),
                action: Action::KeyPress { key: VirtualKey::W },
                repeat: 1,
                delay_after_ms: 0,
                jitter_after_ms: 0,
            },
            MacroStep {
                id: 2,
                enabled: true,
                label: "超长等待".to_owned(),
                action: Action::Delay {
                    ms: 10_000,
                    jitter_ms: 0,
                },
                repeat: 1,
                delay_after_ms: 0,
                jitter_after_ms: 0,
            },
        ];

        engine.start(profile);
        thread::sleep(Duration::from_millis(40));
        let t0 = Instant::now();
        engine.stop("热键急停");

        let event = rx
            .recv_timeout(Duration::from_millis(500))
            .expect("should interrupt promptly");
        assert!(matches!(event, UiEvent::EngineStopped { .. }));
        assert!(t0.elapsed() < Duration::from_millis(250));
        // W 按下后在急停时被 HeldInputGuard 自动抬起。
        assert_eq!(backend.key_downs.load(Ordering::Relaxed), 1);
        assert_eq!(backend.key_ups.load(Ordering::Relaxed), 1);

        engine.shutdown();
    }

    #[test]
    fn jitter_bounds_are_respected() {
        for _ in 0..100 {
            let v = compute_jittered_ms(100, 30);
            assert!((70..=130).contains(&v));
            let v2 = compute_jittered_ms(10, 50);
            assert!(v2 <= 60);
        }
    }
}
