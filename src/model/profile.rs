use serde::{Deserialize, Serialize};

use crate::model::action::{Action, CoordTarget, MouseActionKind, MouseButton};
use crate::model::key::{HotkeyBinding, VirtualKey};

pub const CONFIG_SCHEMA_VERSION: u32 = 1;

/// 应用运行模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppMode {
    #[default]
    Quick,
    Macro,
}

/// 触发方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TriggerMode {
    /// 按一下热键启动，再按一下停止。
    #[default]
    Toggle,
    /// 按住热键持续运行，松开即停止。
    Hold,
}

/// 停止条件。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StopCondition {
    #[default]
    Infinite,
    MaxCount(u64),
    MaxDurationSecs(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopConditionKind {
    Infinite,
    MaxCount,
    MaxDurationSecs,
}

impl StopCondition {
    pub const fn kind(self) -> StopConditionKind {
        match self {
            Self::Infinite => StopConditionKind::Infinite,
            Self::MaxCount(_) => StopConditionKind::MaxCount,
            Self::MaxDurationSecs(_) => StopConditionKind::MaxDurationSecs,
        }
    }
}

/// 快速连点配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickConfig {
    pub action: Action,
    pub interval_ms: u64,
    pub jitter_ms: u64,
}

impl Default for QuickConfig {
    fn default() -> Self {
        Self {
            action: Action::default_quick(),
            interval_ms: 100,
            jitter_ms: 0,
        }
    }
}

/// 宏序列中的单个步骤。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroStep {
    pub id: u64,
    pub enabled: bool,
    pub label: String,
    pub action: Action,
    pub repeat: u32,
    pub delay_after_ms: u64,
    pub jitter_after_ms: u64,
}

impl MacroStep {
    pub fn new(id: u64, action: Action) -> Self {
        Self {
            id,
            enabled: true,
            label: String::new(),
            action,
            repeat: 1,
            delay_after_ms: 100,
            jitter_after_ms: 0,
        }
    }

    /// 卡片第一行标题：仅展示序号与备注（无备注时展示简短动作类型），避免关键信息被截断。
    pub fn card_title(&self, index: usize) -> String {
        let label = self.label.trim();
        let heading = if label.is_empty() {
            match &self.action {
                Action::MouseButton { .. } => "鼠标按键",
                Action::MouseMove { .. } => "鼠标移动",
                Action::MouseWheel { .. } => "鼠标滚轮",
                Action::KeyTap { .. } => "键盘按键",
                Action::KeyPress { .. } => "按下按键",
                Action::KeyRelease { .. } => "抬起按键",
                Action::TypeText { .. } => "输入文本",
                Action::Delay { .. } => "等待延时",
            }
        } else {
            label
        };
        if self.repeat > 1 {
            format!("#{} {} ×{}", index + 1, heading, self.repeat)
        } else {
            format!("#{} {}", index + 1, heading)
        }
    }

    /// 卡片第二行副标题：合并关键动作细节与后置延时，不点开即可看清执行逻辑。
    pub fn card_subtitle(&self) -> String {
        let action_desc = self.action.summary();
        let delay = if self.jitter_after_ms > 0 {
            format!("后置 {}±{}ms", self.delay_after_ms, self.jitter_after_ms)
        } else {
            format!("后置 {}ms", self.delay_after_ms)
        };
        format!("{action_desc} · {delay}")
    }
}

/// 一套完整的自动点击预设方案。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub mode: AppMode,
    pub trigger_mode: TriggerMode,
    pub stop_condition: StopCondition,
    pub quick: QuickConfig,
    pub macro_steps: Vec<MacroStep>,
    #[serde(default)]
    pub macro_loop_delay_ms: u64,
    #[serde(default)]
    pub macro_loop_jitter_ms: u64,
}

impl Profile {
    pub fn default_profile() -> Self {
        Self {
            id: "default".to_owned(),
            name: "默认方案".to_owned(),
            mode: AppMode::Quick,
            trigger_mode: TriggerMode::Toggle,
            stop_condition: StopCondition::Infinite,
            quick: QuickConfig::default(),
            macro_steps: vec![
                MacroStep {
                    id: 1,
                    enabled: true,
                    label: "点击目标".to_owned(),
                    action: Action::MouseButton {
                        button: MouseButton::Left,
                        kind: MouseActionKind::Click,
                        target: CoordTarget::CurrentCursor,
                    },
                    repeat: 1,
                    delay_after_ms: 200,
                    jitter_after_ms: 20,
                },
                MacroStep {
                    id: 2,
                    enabled: true,
                    label: "确认按键".to_owned(),
                    action: Action::KeyTap {
                        key: VirtualKey::Space,
                        modifiers: Default::default(),
                    },
                    repeat: 1,
                    delay_after_ms: 300,
                    jitter_after_ms: 0,
                },
            ],
            macro_loop_delay_ms: 0,
            macro_loop_jitter_ms: 0,
        }
    }

    pub fn next_step_id(&self) -> u64 {
        self.macro_steps
            .iter()
            .map(|s| s.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1)
    }
}

/// 界面主题偏好。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// 全局热键配置。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub toggle: HotkeyBinding,
    pub pick_coord: HotkeyBinding,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            toggle: HotkeyBinding::new(VirtualKey::F6),
            pick_coord: HotkeyBinding::new(VirtualKey::F8),
        }
    }
}

/// 应用持久化根配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    pub schema_version: u32,
    pub active_profile_id: String,
    pub theme: ThemeChoice,
    pub always_on_top: bool,
    pub hotkeys: HotkeyConfig,
    pub profiles: Vec<Profile>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let profile = Profile::default_profile();
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            active_profile_id: profile.id.clone(),
            theme: ThemeChoice::System,
            always_on_top: false,
            hotkeys: HotkeyConfig::default(),
            profiles: vec![profile],
        }
    }
}

impl AppConfig {
    /// 确保至少存在一套方案且 `active_profile_id` 有效。
    pub fn ensure_valid(&mut self) {
        if self.profiles.is_empty() {
            let default = Profile::default_profile();
            self.active_profile_id = default.id.clone();
            self.profiles.push(default);
        }
        if !self.profiles.iter().any(|p| p.id == self.active_profile_id) {
            self.active_profile_id = self.profiles[0].id.clone();
        }
    }

    pub fn active_profile(&self) -> &Profile {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile_id)
            .unwrap_or(&self.profiles[0])
    }

    pub fn active_profile_mut(&mut self) -> &mut Profile {
        let idx = self
            .profiles
            .iter()
            .position(|p| p.id == self.active_profile_id)
            .unwrap_or(0);
        &mut self.profiles[idx]
    }
}
