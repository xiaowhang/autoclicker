use std::collections::HashSet;

use crate::model::action::{Action, CoordTarget, MouseActionKind, MouseButton};
use crate::model::key::{Modifiers, VirtualKey};
use crate::win32::input::InputBackend;

/// 防卡键守卫：记录运行期间所有已按下但尚未抬起的鼠标与键盘键位。
///
/// 无论任务是正常结束、热键急停、出错返回还是异常 panic，`Drop` 时都会按逆序自动释放全部键位。
pub struct HeldInputGuard<'a, B: InputBackend + ?Sized> {
    backend: &'a B,
    pressed_mouse: HashSet<MouseButton>,
    pressed_keys: Vec<VirtualKey>,
}

impl<'a, B: InputBackend + ?Sized> HeldInputGuard<'a, B> {
    pub fn new(backend: &'a B) -> Self {
        Self {
            backend,
            pressed_mouse: HashSet::new(),
            pressed_keys: Vec::new(),
        }
    }

    pub fn move_if_fixed(&mut self, target: CoordTarget) -> Result<(), String> {
        if let CoordTarget::Fixed { x, y } = target {
            self.backend.move_mouse(x, y)?;
        }
        Ok(())
    }

    pub fn mouse_down(&mut self, button: MouseButton) -> Result<(), String> {
        self.backend.mouse_down(button)?;
        self.pressed_mouse.insert(button);
        Ok(())
    }

    pub fn mouse_up(&mut self, button: MouseButton) -> Result<(), String> {
        self.pressed_mouse.remove(&button);
        self.backend.mouse_up(button)
    }

    pub fn mouse_click(&mut self, button: MouseButton) -> Result<(), String> {
        self.mouse_down(button)?;
        self.mouse_up(button)
    }

    pub fn key_down(&mut self, key: VirtualKey) -> Result<(), String> {
        self.backend.key_down(key)?;
        if !self.pressed_keys.contains(&key) {
            self.pressed_keys.push(key);
        }
        Ok(())
    }

    pub fn key_up(&mut self, key: VirtualKey) -> Result<(), String> {
        if let Some(pos) = self.pressed_keys.iter().rposition(|k| *k == key) {
            self.pressed_keys.remove(pos);
        }
        self.backend.key_up(key)
    }

    pub fn key_tap(&mut self, key: VirtualKey, modifiers: Modifiers) -> Result<(), String> {
        let mod_keys = modifiers.sanitized_for_key(key).to_keys();
        for mk in &mod_keys {
            self.key_down(*mk)?;
        }
        self.key_down(key)?;
        self.key_up(key)?;
        for mk in mod_keys.iter().rev() {
            self.key_up(*mk)?;
        }
        Ok(())
    }

    /// 执行单个动作（不含 `Action::Delay` 的等待部分，等待由引擎统一处理以支持毫秒级中断）。
    pub fn execute_non_delay(&mut self, action: &Action) -> Result<(), String> {
        match action {
            Action::MouseButton {
                button,
                kind,
                target,
            } => {
                self.move_if_fixed(*target)?;
                match kind {
                    MouseActionKind::Click => self.mouse_click(*button),
                    MouseActionKind::DoubleClick => {
                        self.mouse_click(*button)?;
                        self.mouse_click(*button)
                    }
                    MouseActionKind::Press => self.mouse_down(*button),
                    MouseActionKind::Release => self.mouse_up(*button),
                }
            }
            Action::MouseMove { x, y } => self.backend.move_mouse(*x, *y),
            Action::MouseWheel { delta, target } => {
                self.move_if_fixed(*target)?;
                self.backend.mouse_wheel(*delta)
            }
            Action::KeyTap { key, modifiers } => self.key_tap(*key, *modifiers),
            Action::KeyPress { key } => self.key_down(*key),
            Action::KeyRelease { key } => self.key_up(*key),
            Action::TypeText { text } => self.backend.type_unicode_text(text),
            Action::Delay { .. } => Ok(()),
        }
    }

    /// 立即释放全部仍处于按下状态的键盘与鼠标键位（忽略单键释放错误以尽量清空所有键）。
    pub fn release_all(&mut self) {
        while let Some(key) = self.pressed_keys.pop() {
            let _ = self.backend.key_up(key);
        }
        let buttons: Vec<MouseButton> = self.pressed_mouse.drain().collect();
        for button in buttons {
            let _ = self.backend.mouse_up(button);
        }
    }
}

impl<B: InputBackend + ?Sized> Drop for HeldInputGuard<'_, B> {
    fn drop(&mut self) {
        self.release_all();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct MockBackend {
        events: Mutex<Vec<String>>,
    }

    impl MockBackend {
        fn push(&self, s: String) {
            self.events.lock().unwrap().push(s);
        }
        fn take(&self) -> Vec<String> {
            self.events.lock().unwrap().clone()
        }
    }

    impl InputBackend for MockBackend {
        fn move_mouse(&self, x: i32, y: i32) -> Result<(), String> {
            self.push(format!("move:{x},{y}"));
            Ok(())
        }
        fn mouse_down(&self, button: MouseButton) -> Result<(), String> {
            self.push(format!("mdown:{button:?}"));
            Ok(())
        }
        fn mouse_up(&self, button: MouseButton) -> Result<(), String> {
            self.push(format!("mup:{button:?}"));
            Ok(())
        }
        fn mouse_wheel(&self, delta: i32) -> Result<(), String> {
            self.push(format!("wheel:{delta}"));
            Ok(())
        }
        fn key_down(&self, key: VirtualKey) -> Result<(), String> {
            self.push(format!("kdown:{key:?}"));
            Ok(())
        }
        fn key_up(&self, key: VirtualKey) -> Result<(), String> {
            self.push(format!("kup:{key:?}"));
            Ok(())
        }
        fn type_unicode_text(&self, text: &str) -> Result<(), String> {
            self.push(format!("text:{text}"));
            Ok(())
        }
    }

    #[test]
    fn releases_held_inputs_in_reverse_order_on_drop() {
        let backend = MockBackend::default();
        {
            let mut guard = HeldInputGuard::new(&backend);
            guard.key_down(VirtualKey::LCtrl).unwrap();
            guard.key_down(VirtualKey::A).unwrap();
            guard.mouse_down(MouseButton::Left).unwrap();
        }
        let events = backend.take();
        assert_eq!(
            events,
            vec![
                "kdown:LCtrl",
                "kdown:A",
                "mdown:Left",
                "kup:A",
                "kup:LCtrl",
                "mup:Left",
            ]
        );
    }

    #[test]
    fn key_tap_with_modifiers_presses_and_releases_cleanly() {
        let backend = MockBackend::default();
        let mut guard = HeldInputGuard::new(&backend);
        let mods = Modifiers {
            ctrl: true,
            shift: true,
            alt: false,
            win: false,
        };
        guard.key_tap(VirtualKey::C, mods).unwrap();
        drop(guard);

        assert_eq!(
            backend.take(),
            vec![
                "kdown:LCtrl",
                "kdown:LShift",
                "kdown:C",
                "kup:C",
                "kup:LShift",
                "kup:LCtrl",
            ]
        );
    }
}
