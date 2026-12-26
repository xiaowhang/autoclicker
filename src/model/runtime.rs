use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::model::profile::{HotkeyConfig, Profile, TriggerMode};

/// 跨线程共享的轻量运行态快照，用于状态栏低开销读取。
#[derive(Debug, Default)]
pub struct SharedRuntime {
    pub running: AtomicBool,
    pub cycle_count: AtomicU64,
    pub action_count: AtomicU64,
    pub current_step_index: AtomicU64, // u64::MAX 表示无步骤
    pub cursor_x: AtomicU64,           // i32 按位存储
    pub cursor_y: AtomicU64,           // i32 按位存储
    pub started_at: Mutex<Option<Instant>>,
    pub last_stop_reason: Mutex<Option<String>>,
}

impl SharedRuntime {
    pub fn new() -> Arc<Self> {
        let rt = Self::default();
        rt.current_step_index.store(u64::MAX, Ordering::Relaxed);
        Arc::new(rt)
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn set_cursor(&self, x: i32, y: i32) {
        self.cursor_x.store(x as u32 as u64, Ordering::Relaxed);
        self.cursor_y.store(y as u32 as u64, Ordering::Relaxed);
    }

    pub fn cursor(&self) -> (i32, i32) {
        let x = self.cursor_x.load(Ordering::Relaxed) as u32 as i32;
        let y = self.cursor_y.load(Ordering::Relaxed) as u32 as i32;
        (x, y)
    }

    pub fn elapsed_secs(&self) -> u64 {
        if !self.is_running() {
            return 0;
        }
        self.started_at
            .lock()
            .ok()
            .and_then(|g| g.map(|t| t.elapsed().as_secs()))
            .unwrap_or(0)
    }

    pub fn current_step(&self) -> Option<usize> {
        let raw = self.current_step_index.load(Ordering::Relaxed);
        if raw == u64::MAX {
            None
        } else {
            Some(raw as usize)
        }
    }
}

/// 发往执行引擎的控制指令。
#[derive(Debug, Clone)]
pub enum EngineCommand {
    Start(Profile),
    Stop,
    Shutdown,
}

/// 发往全局热键线程的配置同步指令。
#[derive(Debug, Clone)]
pub enum HotkeyCommand {
    Update {
        hotkeys: HotkeyConfig,
        trigger_mode: TriggerMode,
        suspended: bool,
    },
    Shutdown,
}

/// 后台线程推送给 CPUI 主线程的界面事件。
#[derive(Debug, Clone)]
pub enum UiEvent {
    ToggleRequested,
    HoldStartRequested,
    HoldStopRequested,
    CoordPicked { x: i32, y: i32 },
    HotkeyStatus { warning: Option<String> },
    EngineStopped { reason: String },
    EngineError { message: String },
}
