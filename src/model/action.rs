use serde::{Deserialize, Serialize};

use crate::model::key::{Modifiers, VirtualKey};

/// 鼠标目标坐标模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoordTarget {
    /// 跟随当前鼠标指针位置。
    CurrentCursor,
    /// 移动并作用于指定物理屏幕坐标（支持多显示器负坐标）。
    Fixed { x: i32, y: i32 },
}

impl CoordTarget {
    pub const fn is_fixed(self) -> bool {
        matches!(self, Self::Fixed { .. })
    }

    pub fn summary(self) -> String {
        match self {
            Self::CurrentCursor => "当前鼠标".to_owned(),
            Self::Fixed { x, y } => format!("({x}, {y})"),
        }
    }
}

/// 鼠标按键类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

impl MouseButton {
    pub const OPTIONS: &'static [(MouseButton, &'static str)] = &[
        (Self::Left, "鼠标左键"),
        (Self::Right, "鼠标右键"),
        (Self::Middle, "鼠标中键"),
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "左键",
            Self::Right => "右键",
            Self::Middle => "中键",
        }
    }
}

/// 鼠标按键触发方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MouseActionKind {
    Click,
    DoubleClick,
    Press,
    Release,
}

impl MouseActionKind {
    pub const OPTIONS: &'static [(MouseActionKind, &'static str)] = &[
        (Self::Click, "单击"),
        (Self::DoubleClick, "双击"),
        (Self::Press, "按下不放"),
        (Self::Release, "抬起释放"),
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Click => "单击",
            Self::DoubleClick => "双击",
            Self::Press => "按下",
            Self::Release => "抬起",
        }
    }
}

/// 界面用于切换动作类别的轻量标签枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    MouseButton,
    MouseMove,
    MouseWheel,
    KeyTap,
    KeyPress,
    KeyRelease,
    TypeText,
    Delay,
}

impl ActionKind {
    pub const ALL_OPTIONS: &'static [(ActionKind, &'static str)] = &[
        (Self::MouseButton, "鼠标按键"),
        (Self::MouseMove, "鼠标移动"),
        (Self::MouseWheel, "鼠标滚轮"),
        (Self::KeyTap, "键盘点击 / 组合键"),
        (Self::KeyPress, "键盘按下"),
        (Self::KeyRelease, "键盘抬起"),
        (Self::TypeText, "输入文本"),
        (Self::Delay, "纯等待延时"),
    ];

    pub const QUICK_OPTIONS: &'static [(ActionKind, &'static str)] = &[
        (Self::MouseButton, "鼠标按键"),
        (Self::MouseWheel, "鼠标滚轮"),
        (Self::KeyTap, "键盘点击 / 组合键"),
        (Self::TypeText, "输入文本"),
    ];
}

/// 可执行的鼠标、键盘或等待动作。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    MouseButton {
        button: MouseButton,
        kind: MouseActionKind,
        target: CoordTarget,
    },
    MouseMove {
        x: i32,
        y: i32,
    },
    MouseWheel {
        /// 滚动格数：正值向上滚，负值向下滚。
        delta: i32,
        target: CoordTarget,
    },
    KeyTap {
        key: VirtualKey,
        modifiers: Modifiers,
    },
    KeyPress {
        key: VirtualKey,
    },
    KeyRelease {
        key: VirtualKey,
    },
    TypeText {
        text: String,
    },
    Delay {
        ms: u64,
        jitter_ms: u64,
    },
}

impl Action {
    pub fn default_quick() -> Self {
        Self::MouseButton {
            button: MouseButton::Left,
            kind: MouseActionKind::Click,
            target: CoordTarget::CurrentCursor,
        }
    }

    pub fn kind(&self) -> ActionKind {
        match self {
            Self::MouseButton { .. } => ActionKind::MouseButton,
            Self::MouseMove { .. } => ActionKind::MouseMove,
            Self::MouseWheel { .. } => ActionKind::MouseWheel,
            Self::KeyTap { .. } => ActionKind::KeyTap,
            Self::KeyPress { .. } => ActionKind::KeyPress,
            Self::KeyRelease { .. } => ActionKind::KeyRelease,
            Self::TypeText { .. } => ActionKind::TypeText,
            Self::Delay { .. } => ActionKind::Delay,
        }
    }

    /// 将当前动作切换为目标类别，尽量保留坐标等已有信息。
    pub fn default_for_kind(kind: ActionKind) -> Self {
        match kind {
            ActionKind::MouseButton => Self::MouseButton {
                button: MouseButton::Left,
                kind: MouseActionKind::Click,
                target: CoordTarget::CurrentCursor,
            },
            ActionKind::MouseMove => Self::MouseMove { x: 0, y: 0 },
            ActionKind::MouseWheel => Self::MouseWheel {
                delta: -3,
                target: CoordTarget::CurrentCursor,
            },
            ActionKind::KeyTap => Self::KeyTap {
                key: VirtualKey::Space,
                modifiers: Modifiers::none(),
            },
            ActionKind::KeyPress => Self::KeyPress { key: VirtualKey::W },
            ActionKind::KeyRelease => Self::KeyRelease { key: VirtualKey::W },
            ActionKind::TypeText => Self::TypeText {
                text: String::new(),
            },
            ActionKind::Delay => Self::Delay {
                ms: 500,
                jitter_ms: 0,
            },
        }
    }

    /// 供步骤列表与状态提示使用的中文摘要。
    pub fn summary(&self) -> String {
        match self {
            Self::MouseButton {
                button,
                kind,
                target,
            } => format!("{}{} @ {}", button.label(), kind.label(), target.summary()),
            Self::MouseMove { x, y } => format!("移动鼠标到 ({x}, {y})"),
            Self::MouseWheel { delta, target } => {
                let dir = if *delta >= 0 { "向上" } else { "向下" };
                format!(
                    "滚轮{}{}格 @ {}",
                    dir,
                    delta.unsigned_abs(),
                    target.summary()
                )
            }
            Self::KeyTap { key, modifiers } => {
                let effective_mods = modifiers.sanitized_for_key(*key);
                format!(
                    "按键 {}{}",
                    effective_mods.format_prefix(),
                    key.short_label()
                )
            }
            Self::KeyPress { key } => format!("按下 {}", key.short_label()),
            Self::KeyRelease { key } => format!("抬起 {}", key.short_label()),
            Self::TypeText { text } => {
                let preview: String = text.chars().take(16).collect();
                if text.chars().count() > 16 {
                    format!("输入文本 \"{preview}…\"")
                } else {
                    format!("输入文本 \"{preview}\"")
                }
            }
            Self::Delay { ms, jitter_ms } => {
                if *jitter_ms > 0 {
                    format!("等待 {ms}ms (±{jitter_ms}ms)")
                } else {
                    format!("等待 {ms}ms")
                }
            }
        }
    }
}
