use crate::model::action::MouseButton;
use crate::model::key::VirtualKey;

/// 抽象输入后端接口，便于在单元测试中替换真实的 Win32 `SendInput` 实现。
pub trait InputBackend: Send + Sync {
    fn move_mouse(&self, x: i32, y: i32) -> Result<(), String>;
    fn mouse_down(&self, button: MouseButton) -> Result<(), String>;
    fn mouse_up(&self, button: MouseButton) -> Result<(), String>;
    fn mouse_wheel(&self, delta_notches: i32) -> Result<(), String>;
    fn key_down(&self, key: VirtualKey) -> Result<(), String>;
    fn key_up(&self, key: VirtualKey) -> Result<(), String>;
    fn type_unicode_text(&self, text: &str) -> Result<(), String>;
}

/// 将虚拟桌面上的物理像素坐标 `(x, y)` 归一化为 `SendInput` 所需的 `[0, 65535]` 绝对坐标。
///
/// 使用虚拟桌面原点 `(vx, vy)` 与总宽高 `(vw, vh)`，以兼容主屏左侧或上方的副显示器负坐标。
pub fn virtual_screen_to_absolute(
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
    vw: i32,
    vh: i32,
) -> (i32, i32) {
    let w = vw.max(1) as f64;
    let h = vh.max(1) as f64;
    // 加 0.5 居中落点，避免高分辨率下向下取整偏移 1 像素。
    let norm_x = (((x - vx) as f64 + 0.5) * 65535.0 / w).round();
    let norm_y = (((y - vy) as f64 + 0.5) * 65535.0 / h).round();
    (
        norm_x.clamp(0.0, 65535.0) as i32,
        norm_y.clamp(0.0, 65535.0) as i32,
    )
}

/// 读取当前全局鼠标物理像素坐标。
pub fn get_cursor_pos() -> Option<(i32, i32)> {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) != 0 {
            Some((pt.x, pt.y))
        } else {
            None
        }
    }

    #[cfg(not(windows))]
    {
        None
    }
}

/// 检查指定 Win32 虚拟键当前是否处于按下状态。
pub fn is_vk_pressed(vk: u16) -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        (GetAsyncKeyState(i32::from(vk)) as u16 & 0x8000) != 0
    }

    #[cfg(not(windows))]
    {
        let _ = vk;
        false
    }
}

/// Windows 原生 `SendInput` 后端。
#[derive(Debug, Default, Clone, Copy)]
pub struct Win32InputBackend;

#[cfg(windows)]
impl Win32InputBackend {
    fn send_inputs(
        inputs: &[windows_sys::Win32::UI::Input::KeyboardAndMouse::INPUT],
    ) -> Result<(), String> {
        use std::mem::size_of;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{INPUT, SendInput};

        if inputs.is_empty() {
            return Ok(());
        }
        let sent = unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<INPUT>() as i32,
            )
        };
        if sent == 0 {
            Err("SendInput 调用被系统拦截（目标窗口可能需要管理员权限）".to_owned())
        } else {
            Ok(())
        }
    }

    fn mouse_input(
        dx: i32,
        dy: i32,
        mouse_data: u32,
        flags: u32,
    ) -> windows_sys::Win32::UI::Input::KeyboardAndMouse::INPUT {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_MOUSE, MOUSEINPUT,
        };
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    mouseData: mouse_data,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn key_input(
        key: VirtualKey,
        key_up: bool,
    ) -> windows_sys::Win32::UI::Input::KeyboardAndMouse::INPUT {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
            MAPVK_VK_TO_VSC, MapVirtualKeyW,
        };

        let vk = key.vk_code();
        // 同时填充虚拟键码与硬件扫描码，兼顾常规桌面软件与 DirectInput / RawInput 游戏。
        let scan = unsafe { MapVirtualKeyW(u32::from(vk), MAPVK_VK_TO_VSC) as u16 };
        let mut flags = 0u32;
        if key.is_extended() {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if key_up {
            flags |= KEYEVENTF_KEYUP;
        }
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }
}

#[cfg(windows)]
impl InputBackend for Win32InputBackend {
    fn move_mouse(&self, x: i32, y: i32) -> Result<(), String> {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
        };

        let (vx, vy, vw, vh) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_CYVIRTUALSCREEN),
            )
        };
        let (abs_x, abs_y) = virtual_screen_to_absolute(x, y, vx, vy, vw, vh);
        let input = Self::mouse_input(
            abs_x,
            abs_y,
            0,
            MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
        );
        Self::send_inputs(&[input])
    }

    fn mouse_down(&self, button: MouseButton) -> Result<(), String> {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_RIGHTDOWN,
        };
        let flag = match button {
            MouseButton::Left => MOUSEEVENTF_LEFTDOWN,
            MouseButton::Right => MOUSEEVENTF_RIGHTDOWN,
            MouseButton::Middle => MOUSEEVENTF_MIDDLEDOWN,
        };
        Self::send_inputs(&[Self::mouse_input(0, 0, 0, flag)])
    }

    fn mouse_up(&self, button: MouseButton) -> Result<(), String> {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTUP,
        };
        let flag = match button {
            MouseButton::Left => MOUSEEVENTF_LEFTUP,
            MouseButton::Right => MOUSEEVENTF_RIGHTUP,
            MouseButton::Middle => MOUSEEVENTF_MIDDLEUP,
        };
        Self::send_inputs(&[Self::mouse_input(0, 0, 0, flag)])
    }

    fn mouse_wheel(&self, delta_notches: i32) -> Result<(), String> {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_WHEEL;
        use windows_sys::Win32::UI::WindowsAndMessaging::WHEEL_DELTA;
        let amount = delta_notches.saturating_mul(WHEEL_DELTA as i32);
        Self::send_inputs(&[Self::mouse_input(0, 0, amount as u32, MOUSEEVENTF_WHEEL)])
    }

    fn key_down(&self, key: VirtualKey) -> Result<(), String> {
        Self::send_inputs(&[Self::key_input(key, false)])
    }

    fn key_up(&self, key: VirtualKey) -> Result<(), String> {
        Self::send_inputs(&[Self::key_input(key, true)])
    }

    fn type_unicode_text(&self, text: &str) -> Result<(), String> {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        };

        if text.is_empty() {
            return Ok(());
        }
        let mut inputs = Vec::with_capacity(text.len() * 2);
        for unit in text.encode_utf16() {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
        }
        Self::send_inputs(&inputs)
    }
}

#[cfg(not(windows))]
impl InputBackend for Win32InputBackend {
    fn move_mouse(&self, _x: i32, _y: i32) -> Result<(), String> {
        Err("仅支持 Windows 平台".to_owned())
    }
    fn mouse_down(&self, _button: MouseButton) -> Result<(), String> {
        Err("仅支持 Windows 平台".to_owned())
    }
    fn mouse_up(&self, _button: MouseButton) -> Result<(), String> {
        Err("仅支持 Windows 平台".to_owned())
    }
    fn mouse_wheel(&self, _delta_notches: i32) -> Result<(), String> {
        Err("仅支持 Windows 平台".to_owned())
    }
    fn key_down(&self, _key: VirtualKey) -> Result<(), String> {
        Err("仅支持 Windows 平台".to_owned())
    }
    fn key_up(&self, _key: VirtualKey) -> Result<(), String> {
        Err("仅支持 Windows 平台".to_owned())
    }
    fn type_unicode_text(&self, _text: &str) -> Result<(), String> {
        Err("仅支持 Windows 平台".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::virtual_screen_to_absolute;

    #[test]
    fn maps_primary_screen_corners() {
        let (x0, y0) = virtual_screen_to_absolute(0, 0, 0, 0, 1920, 1080);
        let (x1, y1) = virtual_screen_to_absolute(1919, 1079, 0, 0, 1920, 1080);
        assert!(x0 <= 20 && y0 <= 40);
        assert!(x1 >= 65500 && y1 >= 65480);
    }

    #[test]
    fn maps_negative_left_monitor_coordinates() {
        // 副屏 1920x1080 位于主屏左侧: vx = -1920, vw = 3840
        let (left_edge, _) = virtual_screen_to_absolute(-1920, 540, -1920, 0, 3840, 1080);
        let (primary_origin, _) = virtual_screen_to_absolute(0, 540, -1920, 0, 3840, 1080);
        assert!(left_edge <= 20);
        assert!((primary_origin - 32768).abs() <= 20);
    }
}
