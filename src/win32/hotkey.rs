use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;

use cpui::Waker;

use crate::model::key::HotkeyBinding;
use crate::model::profile::{HotkeyConfig, TriggerMode};
use crate::model::runtime::{HotkeyCommand, SharedRuntime, UiEvent};
use crate::win32::input::{get_cursor_pos, is_vk_pressed};

const ID_HOTKEY_TOGGLE: i32 = 1;
const ID_HOTKEY_PICK_COORD: i32 = 2;

#[cfg(windows)]
const WM_APP_RELOAD: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 1;

/// 全局热键与鼠标坐标监听线程句柄。
pub struct HotkeyHandle {
    tx: Sender<HotkeyCommand>,
    thread_id: Arc<AtomicU32>,
}

impl HotkeyHandle {
    pub fn spawn(
        initial_hotkeys: HotkeyConfig,
        initial_trigger_mode: TriggerMode,
        runtime: Arc<SharedRuntime>,
        ui_events: Sender<UiEvent>,
        waker: Arc<Mutex<Option<Waker>>>,
    ) -> Self {
        Self::spawn_with_state(
            initial_hotkeys,
            initial_trigger_mode,
            false,
            runtime,
            ui_events,
            waker,
        )
    }

    #[cfg(test)]
    pub fn spawn_suspended(
        initial_hotkeys: HotkeyConfig,
        initial_trigger_mode: TriggerMode,
        runtime: Arc<SharedRuntime>,
        ui_events: Sender<UiEvent>,
        waker: Arc<Mutex<Option<Waker>>>,
    ) -> Self {
        Self::spawn_with_state(
            initial_hotkeys,
            initial_trigger_mode,
            true,
            runtime,
            ui_events,
            waker,
        )
    }

    fn spawn_with_state(
        initial_hotkeys: HotkeyConfig,
        initial_trigger_mode: TriggerMode,
        initial_suspended: bool,
        runtime: Arc<SharedRuntime>,
        ui_events: Sender<UiEvent>,
        waker: Arc<Mutex<Option<Waker>>>,
    ) -> Self {
        let (tx, rx) = channel::<HotkeyCommand>();
        let thread_id = Arc::new(AtomicU32::new(0));
        let tid_clone = Arc::clone(&thread_id);

        thread::Builder::new()
            .name("autoclicker-hotkey".to_owned())
            .spawn(move || {
                run_hotkey_loop(
                    initial_hotkeys,
                    initial_trigger_mode,
                    initial_suspended,
                    rx,
                    tid_clone,
                    runtime,
                    ui_events,
                    waker,
                );
            })
            .expect("failed to spawn hotkey listener thread");

        Self { tx, thread_id }
    }

    /// 同步热键绑定、触发模式或暂停状态（绑定新热键时可先暂停以避免误触发）。
    pub fn update(&self, hotkeys: HotkeyConfig, trigger_mode: TriggerMode, suspended: bool) {
        let _ = self.tx.send(HotkeyCommand::Update {
            hotkeys,
            trigger_mode,
            suspended,
        });
        self.wake_message_loop(false);
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(HotkeyCommand::Shutdown);
        self.wake_message_loop(true);
    }

    fn wake_message_loop(&self, quit: bool) {
        #[cfg(windows)]
        {
            let tid = self.thread_id.load(Ordering::Acquire);
            if tid != 0 {
                unsafe {
                    use windows_sys::Win32::UI::WindowsAndMessaging::{
                        PostThreadMessageW, WM_QUIT,
                    };
                    let msg = if quit { WM_QUIT } else { WM_APP_RELOAD };
                    let _ = PostThreadMessageW(tid, msg, 0, 0);
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = quit;
        }
    }
}

fn wake_ui(waker: &Arc<Mutex<Option<Waker>>>) {
    if let Ok(guard) = waker.lock()
        && let Some(w) = guard.as_ref()
    {
        w.wake();
    }
}

fn is_binding_held(binding: HotkeyBinding) -> bool {
    if !is_vk_pressed(binding.key.vk_code()) {
        return false;
    }
    let m = binding.modifiers;
    let ctrl_ok = !m.ctrl || is_vk_pressed(0x11); // VK_CONTROL
    let shift_ok = !m.shift || is_vk_pressed(0x10); // VK_SHIFT
    let alt_ok = !m.alt || is_vk_pressed(0x12); // VK_MENU
    let win_ok = !m.win || is_vk_pressed(0x5B) || is_vk_pressed(0x5C);
    ctrl_ok && shift_ok && alt_ok && win_ok
}

#[cfg(windows)]
fn register_all(hotkeys: HotkeyConfig, suspended: bool) -> Option<String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey, UnregisterHotKey,
    };

    unsafe {
        let _ = UnregisterHotKey(std::ptr::null_mut(), ID_HOTKEY_TOGGLE);
        let _ = UnregisterHotKey(std::ptr::null_mut(), ID_HOTKEY_PICK_COORD);
    }

    if suspended {
        return None;
    }

    let to_mods = |b: HotkeyBinding| -> u32 {
        let mut flags = MOD_NOREPEAT;
        if b.modifiers.ctrl {
            flags |= MOD_CONTROL;
        }
        if b.modifiers.shift {
            flags |= MOD_SHIFT;
        }
        if b.modifiers.alt {
            flags |= MOD_ALT;
        }
        if b.modifiers.win {
            flags |= MOD_WIN;
        }
        flags
    };

    let mut warnings = Vec::new();
    let ok_toggle = unsafe {
        RegisterHotKey(
            std::ptr::null_mut(),
            ID_HOTKEY_TOGGLE,
            to_mods(hotkeys.toggle),
            u32::from(hotkeys.toggle.key.vk_code()),
        )
    };
    if ok_toggle == 0 {
        warnings.push(format!(
            "启停热键 {} 已被其他程序占用",
            hotkeys.toggle.display_text()
        ));
    }

    if hotkeys.pick_coord == hotkeys.toggle {
        warnings.push("取点热键与启停热键相同，已跳过注册".to_owned());
    } else {
        let ok_pick = unsafe {
            RegisterHotKey(
                std::ptr::null_mut(),
                ID_HOTKEY_PICK_COORD,
                to_mods(hotkeys.pick_coord),
                u32::from(hotkeys.pick_coord.key.vk_code()),
            )
        };
        if ok_pick == 0 {
            warnings.push(format!(
                "取点热键 {} 已被其他程序占用",
                hotkeys.pick_coord.display_text()
            ));
        }
    }

    if warnings.is_empty() {
        None
    } else {
        Some(warnings.join("；"))
    }
}

#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn run_hotkey_loop(
    mut hotkeys: HotkeyConfig,
    mut trigger_mode: TriggerMode,
    mut suspended: bool,
    rx: Receiver<HotkeyCommand>,
    thread_id: Arc<AtomicU32>,
    runtime: Arc<SharedRuntime>,
    ui_events: Sender<UiEvent>,
    waker: Arc<Mutex<Option<Waker>>>,
) {
    use std::mem::zeroed;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetMessageW, KillTimer, MSG, PM_NOREMOVE, PeekMessageW, SetTimer, WM_HOTKEY, WM_TIMER,
    };

    unsafe {
        // 强制创建线程消息队列后再发布线程 ID，防止主线程提前 PostThreadMessageW 失败。
        let mut init_msg: MSG = zeroed();
        let _ = PeekMessageW(&mut init_msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
        thread_id.store(GetCurrentThreadId(), Ordering::Release);
    }

    let mut hold_active = false;
    let mut last_cursor = get_cursor_pos().unwrap_or((0, 0));
    runtime.set_cursor(last_cursor.0, last_cursor.1);
    let mut tick_counter: u32 = 0;

    let initial_warning = register_all(hotkeys, suspended);
    let _ = ui_events.send(UiEvent::HotkeyStatus {
        warning: initial_warning,
    });
    wake_ui(&waker);

    // 25ms 定时器：用于按住触发释放检测与节流式鼠标坐标采样。
    let timer_id = unsafe { SetTimer(std::ptr::null_mut(), 0, 25, None) };

    let mut msg: MSG = unsafe { zeroed() };
    loop {
        let ret = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
        if ret <= 0 {
            break;
        }

        match msg.message {
            WM_HOTKEY => {
                let id = msg.wParam as i32;
                if id == ID_HOTKEY_TOGGLE && !suspended {
                    match trigger_mode {
                        TriggerMode::Toggle => {
                            let _ = ui_events.send(UiEvent::ToggleRequested);
                            wake_ui(&waker);
                        }
                        TriggerMode::Hold => {
                            if !hold_active {
                                hold_active = true;
                                let _ = ui_events.send(UiEvent::HoldStartRequested);
                                wake_ui(&waker);
                            }
                        }
                    }
                } else if id == ID_HOTKEY_PICK_COORD
                    && !suspended
                    && let Some((x, y)) = get_cursor_pos()
                {
                    runtime.set_cursor(x, y);
                    let _ = ui_events.send(UiEvent::CoordPicked { x, y });
                    wake_ui(&waker);
                }
            }
            WM_TIMER => {
                // 按住模式松开检测（25ms 精度）
                if hold_active && !is_binding_held(hotkeys.toggle) {
                    hold_active = false;
                    let _ = ui_events.send(UiEvent::HoldStopRequested);
                    wake_ui(&waker);
                }

                // 鼠标坐标每 ~75ms 采样一次，仅在坐标变化时唤醒 UI 刷新状态栏，保持空闲零开销。
                tick_counter = tick_counter.wrapping_add(1);
                if tick_counter.is_multiple_of(3)
                    && let Some(pos) = get_cursor_pos()
                    && pos != last_cursor
                {
                    last_cursor = pos;
                    runtime.set_cursor(pos.0, pos.1);
                    wake_ui(&waker);
                }
            }
            WM_APP_RELOAD => {
                let mut should_quit = false;
                while let Ok(cmd) = rx.try_recv() {
                    match cmd {
                        HotkeyCommand::Update {
                            hotkeys: next_hk,
                            trigger_mode: next_mode,
                            suspended: next_susp,
                        } => {
                            hotkeys = next_hk;
                            trigger_mode = next_mode;
                            suspended = next_susp;
                            if trigger_mode != TriggerMode::Hold && hold_active {
                                hold_active = false;
                                let _ = ui_events.send(UiEvent::HoldStopRequested);
                            }
                            let warning = register_all(hotkeys, suspended);
                            let _ = ui_events.send(UiEvent::HotkeyStatus { warning });
                            wake_ui(&waker);
                        }
                        HotkeyCommand::Shutdown => {
                            should_quit = true;
                        }
                    }
                }
                if should_quit {
                    break;
                }
            }
            _ => {}
        }
    }

    unsafe {
        if timer_id != 0 {
            let _ = KillTimer(std::ptr::null_mut(), timer_id);
        }
        let _ = UnregisterHotKey(std::ptr::null_mut(), ID_HOTKEY_TOGGLE);
        let _ = UnregisterHotKey(std::ptr::null_mut(), ID_HOTKEY_PICK_COORD);
    }
}

#[cfg(not(windows))]
#[allow(clippy::too_many_arguments)]
fn run_hotkey_loop(
    _hotkeys: HotkeyConfig,
    _trigger_mode: TriggerMode,
    _suspended: bool,
    rx: Receiver<HotkeyCommand>,
    _thread_id: Arc<AtomicU32>,
    _runtime: Arc<SharedRuntime>,
    _ui_events: Sender<UiEvent>,
    _waker: Arc<Mutex<Option<Waker>>>,
) {
    while let Ok(cmd) = rx.recv() {
        if matches!(cmd, HotkeyCommand::Shutdown) {
            break;
        }
    }
}
