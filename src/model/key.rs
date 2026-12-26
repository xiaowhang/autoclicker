use std::fmt;

use cpui::{Key, KeyCode};
use serde::{Deserialize, Serialize};

/// Windows 虚拟键码封装，覆盖字母、数字、标点、功能键、方向键、控制键与小键盘。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VirtualKey {
    // 字母键 A-Z
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    // 主键盘数字 0-9
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    // 常用标点符号键（美式布局 OEM 虚拟键码）
    Backquote,
    Minus,
    Equal,
    BracketLeft,
    BracketRight,
    Backslash,
    Semicolon,
    Quote,
    Comma,
    Period,
    Slash,
    // 功能键 F1-F12
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    // 常用控制与编辑键
    Space,
    Enter,
    Tab,
    Backspace,
    Escape,
    Insert,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    // 方向键
    Up,
    Down,
    Left,
    Right,
    // 修饰键（单独按下/抬起时使用）
    LShift,
    RShift,
    LCtrl,
    RCtrl,
    LAlt,
    RAlt,
    LWin,
    CapsLock,
    // 小键盘常用键
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
}

impl VirtualKey {
    /// 返回对应的 Win32 虚拟键码（VK_*）。
    pub const fn vk_code(self) -> u16 {
        match self {
            Self::A => 0x41,
            Self::B => 0x42,
            Self::C => 0x43,
            Self::D => 0x44,
            Self::E => 0x45,
            Self::F => 0x46,
            Self::G => 0x47,
            Self::H => 0x48,
            Self::I => 0x49,
            Self::J => 0x4A,
            Self::K => 0x4B,
            Self::L => 0x4C,
            Self::M => 0x4D,
            Self::N => 0x4E,
            Self::O => 0x4F,
            Self::P => 0x50,
            Self::Q => 0x51,
            Self::R => 0x52,
            Self::S => 0x53,
            Self::T => 0x54,
            Self::U => 0x55,
            Self::V => 0x56,
            Self::W => 0x57,
            Self::X => 0x58,
            Self::Y => 0x59,
            Self::Z => 0x5A,
            Self::Digit0 => 0x30,
            Self::Digit1 => 0x31,
            Self::Digit2 => 0x32,
            Self::Digit3 => 0x33,
            Self::Digit4 => 0x34,
            Self::Digit5 => 0x35,
            Self::Digit6 => 0x36,
            Self::Digit7 => 0x37,
            Self::Digit8 => 0x38,
            Self::Digit9 => 0x39,
            Self::Backquote => 0xC0,
            Self::Minus => 0xBD,
            Self::Equal => 0xBB,
            Self::BracketLeft => 0xDB,
            Self::BracketRight => 0xDD,
            Self::Backslash => 0xDC,
            Self::Semicolon => 0xBA,
            Self::Quote => 0xDE,
            Self::Comma => 0xBC,
            Self::Period => 0xBE,
            Self::Slash => 0xBF,
            Self::F1 => 0x70,
            Self::F2 => 0x71,
            Self::F3 => 0x72,
            Self::F4 => 0x73,
            Self::F5 => 0x74,
            Self::F6 => 0x75,
            Self::F7 => 0x76,
            Self::F8 => 0x77,
            Self::F9 => 0x78,
            Self::F10 => 0x79,
            Self::F11 => 0x7A,
            Self::F12 => 0x7B,
            Self::Space => 0x20,
            Self::Enter => 0x0D,
            Self::Tab => 0x09,
            Self::Backspace => 0x08,
            Self::Escape => 0x1B,
            Self::Insert => 0x2D,
            Self::Delete => 0x2E,
            Self::Home => 0x24,
            Self::End => 0x23,
            Self::PageUp => 0x21,
            Self::PageDown => 0x22,
            Self::Up => 0x26,
            Self::Down => 0x28,
            Self::Left => 0x25,
            Self::Right => 0x27,
            Self::LShift => 0xA0,
            Self::RShift => 0xA1,
            Self::LCtrl => 0xA2,
            Self::RCtrl => 0xA3,
            Self::LAlt => 0xA4,
            Self::RAlt => 0xA5,
            Self::LWin => 0x5B,
            Self::CapsLock => 0x14,
            Self::Num0 => 0x60,
            Self::Num1 => 0x61,
            Self::Num2 => 0x62,
            Self::Num3 => 0x63,
            Self::Num4 => 0x64,
            Self::Num5 => 0x65,
            Self::Num6 => 0x66,
            Self::Num7 => 0x67,
            Self::Num8 => 0x68,
            Self::Num9 => 0x69,
        }
    }

    /// 将 CPUI 键盘事件中的 [`KeyCode`] 转换为对应的 [`VirtualKey`]。
    pub fn from_cpui_keycode(code: KeyCode) -> Option<Self> {
        match code {
            KeyCode::Named(key) => match key {
                Key::F1 => Some(Self::F1),
                Key::F2 => Some(Self::F2),
                Key::F3 => Some(Self::F3),
                Key::F4 => Some(Self::F4),
                Key::F5 => Some(Self::F5),
                Key::F6 => Some(Self::F6),
                Key::F7 => Some(Self::F7),
                Key::F8 => Some(Self::F8),
                Key::F9 => Some(Self::F9),
                Key::F10 => Some(Self::F10),
                Key::F11 => Some(Self::F11),
                Key::F12 => Some(Self::F12),
                Key::Space => Some(Self::Space),
                Key::Enter => Some(Self::Enter),
                Key::Tab => Some(Self::Tab),
                Key::Backspace => Some(Self::Backspace),
                Key::Escape => Some(Self::Escape),
                Key::Insert => Some(Self::Insert),
                Key::Delete => Some(Self::Delete),
                Key::Home => Some(Self::Home),
                Key::End => Some(Self::End),
                Key::PageUp => Some(Self::PageUp),
                Key::PageDown => Some(Self::PageDown),
                Key::Up => Some(Self::Up),
                Key::Down => Some(Self::Down),
                Key::Left => Some(Self::Left),
                Key::Right => Some(Self::Right),
                _ => None,
            },
            KeyCode::Char(c) => match c.to_ascii_lowercase() {
                'a' => Some(Self::A),
                'b' => Some(Self::B),
                'c' => Some(Self::C),
                'd' => Some(Self::D),
                'e' => Some(Self::E),
                'f' => Some(Self::F),
                'g' => Some(Self::G),
                'h' => Some(Self::H),
                'i' => Some(Self::I),
                'j' => Some(Self::J),
                'k' => Some(Self::K),
                'l' => Some(Self::L),
                'm' => Some(Self::M),
                'n' => Some(Self::N),
                'o' => Some(Self::O),
                'p' => Some(Self::P),
                'q' => Some(Self::Q),
                'r' => Some(Self::R),
                's' => Some(Self::S),
                't' => Some(Self::T),
                'u' => Some(Self::U),
                'v' => Some(Self::V),
                'w' => Some(Self::W),
                'x' => Some(Self::X),
                'y' => Some(Self::Y),
                'z' => Some(Self::Z),
                '0' | ')' => Some(Self::Digit0),
                '1' | '!' => Some(Self::Digit1),
                '2' | '@' => Some(Self::Digit2),
                '3' | '#' => Some(Self::Digit3),
                '4' | '$' => Some(Self::Digit4),
                '5' | '%' => Some(Self::Digit5),
                '6' | '^' => Some(Self::Digit6),
                '7' | '&' => Some(Self::Digit7),
                '8' | '*' => Some(Self::Digit8),
                '9' | '(' => Some(Self::Digit9),
                '`' | '~' => Some(Self::Backquote),
                '-' | '_' => Some(Self::Minus),
                '=' | '+' => Some(Self::Equal),
                '[' | '{' => Some(Self::BracketLeft),
                ']' | '}' => Some(Self::BracketRight),
                '\\' | '|' => Some(Self::Backslash),
                ';' | ':' => Some(Self::Semicolon),
                '\'' | '"' => Some(Self::Quote),
                ',' | '<' => Some(Self::Comma),
                '.' | '>' => Some(Self::Period),
                '/' | '?' => Some(Self::Slash),
                ' ' => Some(Self::Space),
                _ => None,
            },
        }
    }

    /// 是否适合作为全局热键主键（下拉候选表中存在，且排除单独修饰键与 Esc）。
    pub fn is_valid_hotkey(self) -> bool {
        Self::HOTKEY_OPTIONS.iter().any(|(k, _)| *k == self)
    }

    /// 单独按键录入（如 KeyPress/KeyRelease）时，需要补充轮询的修饰键与特殊键集合。
    pub const STANDALONE_POLL_KEYS: &'static [VirtualKey] = &[
        Self::LShift,
        Self::RShift,
        Self::LCtrl,
        Self::RCtrl,
        Self::LAlt,
        Self::RAlt,
        Self::CapsLock,
        Self::Num0,
        Self::Num1,
        Self::Num2,
        Self::Num3,
        Self::Num4,
        Self::Num5,
        Self::Num6,
        Self::Num7,
        Self::Num8,
        Self::Num9,
    ];

    /// 是否属于 Windows 扩展键（需要附带 `KEYEVENTF_EXTENDEDKEY` 标志以兼容游戏和低层输入）。
    pub const fn is_extended(self) -> bool {
        matches!(
            self,
            Self::Insert
                | Self::Delete
                | Self::Home
                | Self::End
                | Self::PageUp
                | Self::PageDown
                | Self::Up
                | Self::Down
                | Self::Left
                | Self::Right
                | Self::RCtrl
                | Self::RAlt
                | Self::LWin
        )
    }

    /// 供界面显示的按键名称。
    pub const fn label(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
            Self::I => "I",
            Self::J => "J",
            Self::K => "K",
            Self::L => "L",
            Self::M => "M",
            Self::N => "N",
            Self::O => "O",
            Self::P => "P",
            Self::Q => "Q",
            Self::R => "R",
            Self::S => "S",
            Self::T => "T",
            Self::U => "U",
            Self::V => "V",
            Self::W => "W",
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::Digit0 => "0",
            Self::Digit1 => "1",
            Self::Digit2 => "2",
            Self::Digit3 => "3",
            Self::Digit4 => "4",
            Self::Digit5 => "5",
            Self::Digit6 => "6",
            Self::Digit7 => "7",
            Self::Digit8 => "8",
            Self::Digit9 => "9",
            Self::Backquote => "` (~)",
            Self::Minus => "- (_)",
            Self::Equal => "= (+)",
            Self::BracketLeft => "[ ({)",
            Self::BracketRight => "] (})",
            Self::Backslash => "\\ (|)",
            Self::Semicolon => "; (:)",
            Self::Quote => "' (\")",
            Self::Comma => ", (<)",
            Self::Period => ". (>)",
            Self::Slash => "/ (?)",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
            Self::F4 => "F4",
            Self::F5 => "F5",
            Self::F6 => "F6",
            Self::F7 => "F7",
            Self::F8 => "F8",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
            Self::F12 => "F12",
            Self::Space => "Space (空格)",
            Self::Enter => "Enter (回车)",
            Self::Tab => "Tab",
            Self::Backspace => "Backspace",
            Self::Escape => "Esc",
            Self::Insert => "Insert",
            Self::Delete => "Delete",
            Self::Home => "Home",
            Self::End => "End",
            Self::PageUp => "PageUp",
            Self::PageDown => "PageDown",
            Self::Up => "↑ (Up)",
            Self::Down => "↓ (Down)",
            Self::Left => "← (Left)",
            Self::Right => "→ (Right)",
            Self::LShift => "Left Shift",
            Self::RShift => "Right Shift",
            Self::LCtrl => "Left Ctrl",
            Self::RCtrl => "Right Ctrl",
            Self::LAlt => "Left Alt",
            Self::RAlt => "Right Alt",
            Self::LWin => "Win",
            Self::CapsLock => "CapsLock",
            Self::Num0 => "Num 0",
            Self::Num1 => "Num 1",
            Self::Num2 => "Num 2",
            Self::Num3 => "Num 3",
            Self::Num4 => "Num 4",
            Self::Num5 => "Num 5",
            Self::Num6 => "Num 6",
            Self::Num7 => "Num 7",
            Self::Num8 => "Num 8",
            Self::Num9 => "Num 9",
        }
    }

    /// 供状态栏和徽章使用的简短名称。
    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Space => "Space",
            Self::Enter => "Enter",
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Backquote => "`",
            Self::Minus => "-",
            Self::Equal => "=",
            Self::BracketLeft => "[",
            Self::BracketRight => "]",
            Self::Backslash => "\\",
            Self::Semicolon => ";",
            Self::Quote => "'",
            Self::Comma => ",",
            Self::Period => ".",
            Self::Slash => "/",
            _ => self.label(),
        }
    }

    /// 供动作下拉框使用的完整键位选项列表。
    pub const ALL_OPTIONS: &'static [(VirtualKey, &'static str)] = &[
        (Self::Space, "Space (空格)"),
        (Self::Enter, "Enter (回车)"),
        (Self::Tab, "Tab"),
        (Self::Escape, "Esc"),
        (Self::Backspace, "Backspace"),
        (Self::A, "A"),
        (Self::B, "B"),
        (Self::C, "C"),
        (Self::D, "D"),
        (Self::E, "E"),
        (Self::F, "F"),
        (Self::G, "G"),
        (Self::H, "H"),
        (Self::I, "I"),
        (Self::J, "J"),
        (Self::K, "K"),
        (Self::L, "L"),
        (Self::M, "M"),
        (Self::N, "N"),
        (Self::O, "O"),
        (Self::P, "P"),
        (Self::Q, "Q"),
        (Self::R, "R"),
        (Self::S, "S"),
        (Self::T, "T"),
        (Self::U, "U"),
        (Self::V, "V"),
        (Self::W, "W"),
        (Self::X, "X"),
        (Self::Y, "Y"),
        (Self::Z, "Z"),
        (Self::Digit0, "0"),
        (Self::Digit1, "1"),
        (Self::Digit2, "2"),
        (Self::Digit3, "3"),
        (Self::Digit4, "4"),
        (Self::Digit5, "5"),
        (Self::Digit6, "6"),
        (Self::Digit7, "7"),
        (Self::Digit8, "8"),
        (Self::Digit9, "9"),
        (Self::Backquote, "` (~)"),
        (Self::Minus, "- (_)"),
        (Self::Equal, "= (+)"),
        (Self::BracketLeft, "[ ({)"),
        (Self::BracketRight, "] (})"),
        (Self::Backslash, "\\ (|)"),
        (Self::Semicolon, "; (:)"),
        (Self::Quote, "' (\")"),
        (Self::Comma, ", (<)"),
        (Self::Period, ". (>)"),
        (Self::Slash, "/ (?)"),
        (Self::F1, "F1"),
        (Self::F2, "F2"),
        (Self::F3, "F3"),
        (Self::F4, "F4"),
        (Self::F5, "F5"),
        (Self::F6, "F6"),
        (Self::F7, "F7"),
        (Self::F8, "F8"),
        (Self::F9, "F9"),
        (Self::F10, "F10"),
        (Self::F11, "F11"),
        (Self::F12, "F12"),
        (Self::Up, "↑ (Up)"),
        (Self::Down, "↓ (Down)"),
        (Self::Left, "← (Left)"),
        (Self::Right, "→ (Right)"),
        (Self::Insert, "Insert"),
        (Self::Delete, "Delete"),
        (Self::Home, "Home"),
        (Self::End, "End"),
        (Self::PageUp, "PageUp"),
        (Self::PageDown, "PageDown"),
        (Self::LShift, "Left Shift"),
        (Self::RShift, "Right Shift"),
        (Self::LCtrl, "Left Ctrl"),
        (Self::RCtrl, "Right Ctrl"),
        (Self::LAlt, "Left Alt"),
        (Self::RAlt, "Right Alt"),
        (Self::LWin, "Win"),
        (Self::CapsLock, "CapsLock"),
        (Self::Num0, "Num 0"),
        (Self::Num1, "Num 1"),
        (Self::Num2, "Num 2"),
        (Self::Num3, "Num 3"),
        (Self::Num4, "Num 4"),
        (Self::Num5, "Num 5"),
        (Self::Num6, "Num 6"),
        (Self::Num7, "Num 7"),
        (Self::Num8, "Num 8"),
        (Self::Num9, "Num 9"),
    ];

    /// 供全局热键设置使用的安全候选按键列表（排除单独修饰键与 Esc）。
    pub const HOTKEY_OPTIONS: &'static [(VirtualKey, &'static str)] = &[
        (Self::F1, "F1"),
        (Self::F2, "F2"),
        (Self::F3, "F3"),
        (Self::F4, "F4"),
        (Self::F5, "F5"),
        (Self::F6, "F6"),
        (Self::F7, "F7"),
        (Self::F8, "F8"),
        (Self::F9, "F9"),
        (Self::F10, "F10"),
        (Self::F11, "F11"),
        (Self::F12, "F12"),
        (Self::Insert, "Insert"),
        (Self::Delete, "Delete"),
        (Self::Home, "Home"),
        (Self::End, "End"),
        (Self::PageUp, "PageUp"),
        (Self::PageDown, "PageDown"),
        (Self::A, "A"),
        (Self::B, "B"),
        (Self::C, "C"),
        (Self::D, "D"),
        (Self::E, "E"),
        (Self::F, "F"),
        (Self::G, "G"),
        (Self::H, "H"),
        (Self::I, "I"),
        (Self::J, "J"),
        (Self::K, "K"),
        (Self::L, "L"),
        (Self::M, "M"),
        (Self::N, "N"),
        (Self::O, "O"),
        (Self::P, "P"),
        (Self::Q, "Q"),
        (Self::R, "R"),
        (Self::S, "S"),
        (Self::T, "T"),
        (Self::U, "U"),
        (Self::V, "V"),
        (Self::W, "W"),
        (Self::X, "X"),
        (Self::Y, "Y"),
        (Self::Z, "Z"),
        (Self::Digit0, "0"),
        (Self::Digit1, "1"),
        (Self::Digit2, "2"),
        (Self::Digit3, "3"),
        (Self::Digit4, "4"),
        (Self::Digit5, "5"),
        (Self::Digit6, "6"),
        (Self::Digit7, "7"),
        (Self::Digit8, "8"),
        (Self::Digit9, "9"),
        (Self::Backquote, "`"),
        (Self::Minus, "-"),
        (Self::Equal, "="),
        (Self::BracketLeft, "["),
        (Self::BracketRight, "]"),
        (Self::Backslash, "\\"),
        (Self::Semicolon, ";"),
        (Self::Quote, "'"),
        (Self::Comma, ","),
        (Self::Period, "."),
        (Self::Slash, "/"),
        (Self::Num0, "Num 0"),
        (Self::Num1, "Num 1"),
        (Self::Num2, "Num 2"),
        (Self::Num3, "Num 3"),
        (Self::Num4, "Num 4"),
        (Self::Num5, "Num 5"),
        (Self::Num6, "Num 6"),
        (Self::Num7, "Num 7"),
        (Self::Num8, "Num 8"),
        (Self::Num9, "Num 9"),
    ];
}

impl fmt::Display for VirtualKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.short_label())
    }
}

/// 组合键修饰键标志。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub win: bool,
}

impl Modifiers {
    pub const fn none() -> Self {
        Self {
            ctrl: false,
            shift: false,
            alt: false,
            win: false,
        }
    }

    /// 清除与主键自身冲突的修饰键（例如主键已是 `LCtrl`/`RCtrl` 时不再同时附加 `Ctrl`）。
    pub fn sanitize_for_key(&mut self, key: VirtualKey) {
        match key {
            VirtualKey::LCtrl | VirtualKey::RCtrl => self.ctrl = false,
            VirtualKey::LShift | VirtualKey::RShift => self.shift = false,
            VirtualKey::LAlt | VirtualKey::RAlt => self.alt = false,
            VirtualKey::LWin => self.win = false,
            _ => {}
        }
    }

    pub fn sanitized_for_key(mut self, key: VirtualKey) -> Self {
        self.sanitize_for_key(key);
        self
    }

    /// 转换为按压顺序的修饰键列表。
    pub fn to_keys(self) -> Vec<VirtualKey> {
        let mut keys = Vec::with_capacity(4);
        if self.ctrl {
            keys.push(VirtualKey::LCtrl);
        }
        if self.shift {
            keys.push(VirtualKey::LShift);
        }
        if self.alt {
            keys.push(VirtualKey::LAlt);
        }
        if self.win {
            keys.push(VirtualKey::LWin);
        }
        keys
    }

    pub fn format_prefix(self) -> String {
        let mut parts = Vec::with_capacity(4);
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.win {
            parts.push("Win");
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!("{}+", parts.join("+"))
        }
    }
}

/// 全局热键绑定定义（修饰键 + 主键）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HotkeyBinding {
    pub modifiers: Modifiers,
    pub key: VirtualKey,
}

impl HotkeyBinding {
    pub const fn new(key: VirtualKey) -> Self {
        Self {
            modifiers: Modifiers::none(),
            key,
        }
    }

    pub fn display_text(self) -> String {
        format!(
            "{}{}",
            self.modifiers.format_prefix(),
            self.key.short_label()
        )
    }
}

impl fmt::Display for HotkeyBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display_text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_cpui_keycodes_including_shifted_symbols_and_named_keys() {
        assert_eq!(
            VirtualKey::from_cpui_keycode(KeyCode::Char('A')),
            Some(VirtualKey::A)
        );
        assert_eq!(
            VirtualKey::from_cpui_keycode(KeyCode::Char('!')),
            Some(VirtualKey::Digit1)
        );
        assert_eq!(
            VirtualKey::from_cpui_keycode(KeyCode::Char('~')),
            Some(VirtualKey::Backquote)
        );
        assert_eq!(
            VirtualKey::from_cpui_keycode(KeyCode::Named(Key::F6)),
            Some(VirtualKey::F6)
        );
        assert_eq!(
            VirtualKey::from_cpui_keycode(KeyCode::Named(Key::Space)),
            Some(VirtualKey::Space)
        );
        assert_eq!(
            VirtualKey::from_cpui_keycode(KeyCode::Named(Key::Up)),
            Some(VirtualKey::Up)
        );
    }

    #[test]
    fn hotkey_validity_rejects_escape_and_modifiers() {
        assert!(VirtualKey::F6.is_valid_hotkey());
        assert!(VirtualKey::A.is_valid_hotkey());
        assert!(VirtualKey::Backquote.is_valid_hotkey());
        assert!(!VirtualKey::Escape.is_valid_hotkey());
        assert!(!VirtualKey::LCtrl.is_valid_hotkey());
    }

    #[test]
    fn sanitize_modifiers_strips_self_conflicting_modifier() {
        let mods = Modifiers {
            ctrl: true,
            shift: true,
            alt: true,
            win: true,
        };
        assert!(!mods.sanitized_for_key(VirtualKey::LCtrl).ctrl);
        assert!(mods.sanitized_for_key(VirtualKey::LCtrl).shift);
        assert!(!mods.sanitized_for_key(VirtualKey::RShift).shift);
        assert!(!mods.sanitized_for_key(VirtualKey::LAlt).alt);
        assert!(!mods.sanitized_for_key(VirtualKey::LWin).win);
    }
}
