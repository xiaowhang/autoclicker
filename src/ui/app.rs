use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpui::{App, AppControl, Appearance, FileDialog, IconName, Tone, Ui, Waker, Window};

use crate::engine::runner::EngineHandle;
use crate::model::action::{Action, CoordTarget};
use crate::model::key::{HotkeyBinding, Modifiers, VirtualKey};
use crate::model::profile::{AppConfig, AppMode, HotkeyConfig, Profile, ThemeChoice, TriggerMode};
use crate::model::runtime::{SharedRuntime, UiEvent};
use crate::storage::config::{
    default_config_path, export_profile, import_profiles, load_config, save_config,
};
use crate::ui::dialogs::{
    DIALOG_DELETE_PROFILE, DIALOG_PROFILE_NAME, DIALOG_SETTINGS, HotkeyCaptureSlot,
    ProfileNameMode, SettingsDialogAction, show_profile_name_dialog, show_settings_dialog,
};
use crate::ui::macro_panel::show_macro_panel;
use crate::ui::quick_panel::show_quick_panel;
use crate::win32::elevation::{is_elevated, relaunch_as_admin};
use crate::win32::hotkey::HotkeyHandle;
use crate::win32::input::is_vk_pressed;

const FILE_DIALOG_IMPORT: &str = "import_profile_json";
const FILE_DIALOG_EXPORT: &str = "export_profile_json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyCaptureTarget {
    ActionKey,
    Hotkey(HotkeyCaptureSlot),
}

#[derive(Debug, Clone)]
struct PendingToast {
    message: String,
    tone: Tone,
}

/// AutoClicker 主应用状态，实现 `cpui::App`。
pub struct AutoClickerApp {
    config: AppConfig,
    config_path: PathBuf,
    runtime: Arc<SharedRuntime>,
    engine: EngineHandle,
    hotkey: HotkeyHandle,
    ui_events_rx: Receiver<UiEvent>,
    waker_slot: Arc<Mutex<Option<Waker>>>,

    is_elevated: bool,
    hotkey_warning: Option<String>,
    selected_step_idx: usize,
    macro_loop_expanded: bool,
    dirty: bool,
    applied_theme: Option<ThemeChoice>,
    applied_topmost: Option<bool>,
    pending_toasts: Vec<PendingToast>,

    // 弹窗与键盘录入状态
    hotkey_draft: HotkeyConfig,
    settings_open: bool,
    key_capture: Option<KeyCaptureTarget>,
    capture_initial_pressed: Vec<VirtualKey>,
    profile_dialog_mode: ProfileNameMode,
    profile_name_input: String,
}

impl AutoClickerApp {
    pub fn new() -> (Self, AppConfig) {
        let config_path = default_config_path();
        let (config, load_warning) = load_config(&config_path);
        let initial_snapshot = config.clone();

        let runtime = SharedRuntime::new();
        let (ui_events_tx, ui_events_rx) = channel::<UiEvent>();
        let waker_slot: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));

        let engine = EngineHandle::spawn(
            Arc::clone(&runtime),
            ui_events_tx.clone(),
            Arc::clone(&waker_slot),
        );
        let hotkey = HotkeyHandle::spawn(
            config.hotkeys,
            config.active_profile().trigger_mode,
            Arc::clone(&runtime),
            ui_events_tx,
            Arc::clone(&waker_slot),
        );

        let mut pending_toasts = Vec::new();
        if let Some(msg) = load_warning {
            pending_toasts.push(PendingToast {
                message: msg,
                tone: Tone::Warning,
            });
        }

        let app = Self {
            hotkey_draft: config.hotkeys,
            config,
            config_path,
            runtime,
            engine,
            hotkey,
            ui_events_rx,
            waker_slot,
            is_elevated: is_elevated(),
            hotkey_warning: None,
            selected_step_idx: 0,
            macro_loop_expanded: false,
            dirty: false,
            applied_theme: None,
            applied_topmost: None,
            pending_toasts,
            settings_open: false,
            key_capture: None,
            capture_initial_pressed: Vec::new(),
            profile_dialog_mode: ProfileNameMode::Create,
            profile_name_input: String::new(),
        };

        (app, initial_snapshot)
    }

    fn push_toast(&mut self, message: impl Into<String>, tone: Tone) {
        self.pending_toasts.push(PendingToast {
            message: message.into(),
            tone,
        });
    }

    fn sync_hotkey_thread(&self) {
        let trigger_mode = self.config.active_profile().trigger_mode;
        let suspended = self.settings_open || self.key_capture.is_some();
        self.hotkey
            .update(self.config.hotkeys, trigger_mode, suspended);
    }

    fn set_key_capture(&mut self, target: Option<KeyCaptureTarget>) {
        if self.key_capture == target {
            return;
        }
        self.key_capture = target;
        self.capture_initial_pressed = if target.is_some() {
            VirtualKey::STANDALONE_POLL_KEYS
                .iter()
                .copied()
                .filter(|k| is_vk_pressed(k.vk_code()))
                .collect()
        } else {
            Vec::new()
        };
        self.sync_hotkey_thread();
    }

    fn open_settings(&mut self, ui: &mut Ui<'_>) {
        self.hotkey_draft = self.config.hotkeys;
        self.settings_open = true;
        self.set_key_capture(None);
        self.sync_hotkey_thread();
        ui.open_dialog(DIALOG_SETTINGS);
    }

    fn persist_config(&mut self, show_success_toast: bool) {
        match save_config(&self.config_path, &self.config) {
            Ok(()) => {
                self.dirty = false;
                if show_success_toast {
                    self.push_toast("配置与预设方案已保存", Tone::Success);
                }
            }
            Err(err) => {
                self.push_toast(err, Tone::Danger);
            }
        }
    }

    fn start_running(&mut self) {
        if self.runtime.is_running() {
            return;
        }
        self.set_key_capture(None);
        let profile = self.config.active_profile().clone();
        self.engine.start(profile);
    }

    fn stop_running(&mut self, reason: &str) {
        if self.runtime.is_running() {
            self.engine.stop(reason);
        }
    }

    fn toggle_running(&mut self, trigger_source: &str) {
        if self.runtime.is_running() {
            self.stop_running(trigger_source);
        } else {
            self.start_running();
        }
    }

    /// 全局热键取点：写入当前编辑的固定坐标字段（若处于跟随鼠标模式则自动切换为固定坐标）。
    fn apply_picked_coord(&mut self, x: i32, y: i32) {
        let selected_idx = self.selected_step_idx;
        let profile = self.config.active_profile_mut();
        let applied = match profile.mode {
            AppMode::Quick => apply_coord_to_action(&mut profile.quick.action, x, y),
            AppMode::Macro => {
                if let Some(step) = profile.macro_steps.get_mut(selected_idx) {
                    apply_coord_to_action(&mut step.action, x, y)
                } else {
                    false
                }
            }
        };

        if applied {
            self.dirty = true;
            self.push_toast(
                format!("已捕获屏幕坐标 ({x}, {y}) 并填入当前动作"),
                Tone::Success,
            );
        } else {
            self.push_toast(
                format!("当前鼠标坐标: ({x}, {y})（当前动作不含坐标字段）"),
                Tone::Neutral,
            );
        }
    }

    /// 处理活跃的“键盘录入”监听，捕获键盘输入并写入目标动作或热键草稿。
    fn process_key_capture(&mut self, ui: &mut Ui<'_>) {
        let Some(target) = self.key_capture else {
            return;
        };

        // 清除控件焦点，避免 Space / Enter / Tab 在录入期间误触界面按钮或跳转焦点。
        ui.clear_focus();

        // 1. 优先消费 CPUI 本帧捕获的按键事件（覆盖字母、数字、标点、功能键、方向键、控制键与修饰键组合）。
        if let Some(shortcut) = ui.input().shortcuts.first().copied()
            && let Some(vk) = VirtualKey::from_cpui_keycode(shortcut.key)
        {
            let win_held = is_vk_pressed(0x5B) || is_vk_pressed(0x5C);
            let mods = Modifiers {
                ctrl: shortcut.mods.ctrl,
                shift: shortcut.mods.shift,
                alt: shortcut.mods.alt,
                win: win_held,
            };

            match target {
                KeyCaptureTarget::ActionKey => {
                    let applied = self.apply_captured_action_key(vk, mods);
                    self.set_key_capture(None);
                    if let Some(desc) = applied {
                        self.dirty = true;
                        self.push_toast(format!("已录入按键: {desc}"), Tone::Success);
                    }
                }
                KeyCaptureTarget::Hotkey(slot) => {
                    if vk == VirtualKey::Escape && mods == Modifiers::none() {
                        self.set_key_capture(None);
                        return;
                    }
                    if !vk.is_valid_hotkey() {
                        self.push_toast(
                            "该按键不支持设为全局热键，请选择字母、数字、标点或功能键",
                            Tone::Warning,
                        );
                        return;
                    }
                    let binding = HotkeyBinding {
                        modifiers: mods,
                        key: vk,
                    };
                    match slot {
                        HotkeyCaptureSlot::Toggle => self.hotkey_draft.toggle = binding,
                        HotkeyCaptureSlot::PickCoord => self.hotkey_draft.pick_coord = binding,
                    }
                    self.set_key_capture(None);
                    self.push_toast(
                        format!("已录入热键: {}", binding.display_text()),
                        Tone::Success,
                    );
                }
            }
            return;
        }

        // 2. 对于 KeyPress / KeyRelease 单键动作，额外轮询独立修饰键（Left Shift/Ctrl/Alt/CapsLock）与小键盘。
        if target == KeyCaptureTarget::ActionKey && self.is_single_key_hold_action() {
            self.capture_initial_pressed
                .retain(|k| is_vk_pressed(k.vk_code()));

            for &vk in VirtualKey::STANDALONE_POLL_KEYS {
                if is_vk_pressed(vk.vk_code()) && !self.capture_initial_pressed.contains(&vk) {
                    let applied = self.apply_captured_action_key(vk, Modifiers::none());
                    self.set_key_capture(None);
                    if let Some(desc) = applied {
                        self.dirty = true;
                        self.push_toast(format!("已录入按键: {desc}"), Tone::Success);
                    }
                    return;
                }
            }
            ui.request_repaint_after(Duration::from_millis(30));
        }
    }

    fn is_single_key_hold_action(&self) -> bool {
        let profile = self.config.active_profile();
        let action = match profile.mode {
            AppMode::Quick => Some(&profile.quick.action),
            AppMode::Macro => profile
                .macro_steps
                .get(self.selected_step_idx)
                .map(|s| &s.action),
        };
        matches!(
            action,
            Some(Action::KeyPress { .. } | Action::KeyRelease { .. })
        )
    }

    fn apply_captured_action_key(&mut self, vk: VirtualKey, mods: Modifiers) -> Option<String> {
        let selected_idx = self.selected_step_idx;
        let profile = self.config.active_profile_mut();
        let action = match profile.mode {
            AppMode::Quick => Some(&mut profile.quick.action),
            AppMode::Macro => profile
                .macro_steps
                .get_mut(selected_idx)
                .map(|s| &mut s.action),
        }?;

        match action {
            Action::KeyTap { key, modifiers } => {
                let sanitized = mods.sanitized_for_key(vk);
                *key = vk;
                *modifiers = sanitized;
                Some(format!("{}{}", sanitized.format_prefix(), vk.short_label()))
            }
            Action::KeyPress { key } | Action::KeyRelease { key } => {
                *key = vk;
                Some(vk.short_label().to_owned())
            }
            _ => None,
        }
    }

    fn drain_events(&mut self) {
        let events: Vec<UiEvent> = self.ui_events_rx.try_iter().collect();
        for event in events {
            match event {
                UiEvent::ToggleRequested => self.toggle_running("全局热键停止"),
                UiEvent::HoldStartRequested => self.start_running(),
                UiEvent::HoldStopRequested => self.stop_running("按住键已松开"),
                UiEvent::CoordPicked { x, y } => self.apply_picked_coord(x, y),
                UiEvent::HotkeyStatus { warning } => self.hotkey_warning = warning,
                UiEvent::EngineStopped { reason } => {
                    self.push_toast(reason, Tone::Neutral);
                }
                UiEvent::EngineError { message } => {
                    self.push_toast(message, Tone::Danger);
                }
            }
        }
    }

    fn handle_file_dialogs(&mut self, ui: &mut Ui<'_>) {
        if let Some([path]) = ui.file_dialog_result(FILE_DIALOG_EXPORT) {
            let path = path.clone();
            match export_profile(&path, self.config.active_profile()) {
                Ok(()) => {
                    self.push_toast(format!("已导出方案到 {}", path.display()), Tone::Success)
                }
                Err(err) => self.push_toast(err, Tone::Danger),
            }
        }

        if let Some([path]) = ui.file_dialog_result(FILE_DIALOG_IMPORT) {
            let path = path.clone();
            match import_profiles(&path) {
                Ok(imported) => {
                    let count = imported.len();
                    for mut p in imported {
                        p.id = generate_profile_id();
                        if p.name.trim().is_empty() {
                            p.name = "导入方案".to_owned();
                        }
                        self.config.active_profile_id = p.id.clone();
                        self.config.profiles.push(p);
                    }
                    self.selected_step_idx = 0;
                    self.dirty = true;
                    self.sync_hotkey_thread();
                    self.persist_config(false);
                    self.push_toast(format!("已成功导入 {count} 套预设方案"), Tone::Success);
                }
                Err(err) => self.push_toast(err, Tone::Danger),
            }
        }
    }
}

impl App for AutoClickerApp {
    fn update(&mut self, app: &mut AppControl<'_>) {
        if let Ok(mut slot) = self.waker_slot.lock()
            && slot.is_none()
        {
            *slot = Some(app.waker());
        }
        self.drain_events();
        if app.windows().is_empty() {
            app.quit();
        }
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        self.engine.shutdown();
        self.hotkey.shutdown();
        let _ = save_config(&self.config_path, &self.config);
        true
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        if let Ok(mut slot) = self.waker_slot.lock()
            && slot.is_none()
        {
            *slot = Some(ui.waker());
        }

        self.drain_events();
        self.process_key_capture(ui);
        self.handle_file_dialogs(ui);

        // 同步主题与窗口置顶
        if self.applied_theme != Some(self.config.theme) {
            let appearance = match self.config.theme {
                ThemeChoice::System => Appearance::System,
                ThemeChoice::Light => Appearance::Light,
                ThemeChoice::Dark => Appearance::Dark,
            };
            ui.set_appearance(appearance);
            self.applied_theme = Some(self.config.theme);
        }
        if self.applied_topmost != Some(self.config.always_on_top) {
            ui.set_always_on_top(self.config.always_on_top);
            self.applied_topmost = Some(self.config.always_on_top);
        }

        // 弹出后台队列中的提示消息
        for toast in self.pending_toasts.drain(..) {
            ui.toast(toast.message).tone(toast.tone);
        }

        let running = self.runtime.is_running();
        let live_cursor = self.runtime.cursor();
        let running_step = self.runtime.current_step();
        let pick_hotkey = self.config.hotkeys.pick_coord;
        let toggle_hotkey = self.config.hotkeys.toggle;

        if running {
            ui.request_repaint_after(Duration::from_millis(250));
        }

        // 顶层四段式界面布局
        ui.column().fill().children(|ui| {
            // 1. 瘦身后的顶部工具栏：左主导航 | 中预设管理(含⋯菜单) | 右置顶图钉 + 设置齿轮
            self.show_top_bar(ui, running);
            ui.separator();

            // 可选警告条（热键冲突时显示）
            if let Some(warning) = self.hotkey_warning.clone() {
                ui.row().w_fill().px(16).pt(10).children(|ui| {
                    ui.alert(warning).warning();
                });
            }

            // 2. 主内容区（运行期间锁定编辑以防配置漂移）
            let mut config_changed = false;
            let mut action_capturing = self.key_capture == Some(KeyCaptureTarget::ActionKey);
            ui.column()
                .fill()
                .min_w(0)
                .disabled(running)
                .children(|ui| {
                    let active_mode = self.config.active_profile().mode;
                    match active_mode {
                        AppMode::Quick => {
                            let profile = self.config.active_profile_mut();
                            config_changed |= show_quick_panel(
                                ui,
                                profile,
                                pick_hotkey,
                                live_cursor,
                                &mut action_capturing,
                            );
                        }
                        AppMode::Macro => {
                            let profile = self.config.active_profile_mut();
                            config_changed |= show_macro_panel(
                                ui,
                                profile,
                                &mut self.selected_step_idx,
                                &mut self.macro_loop_expanded,
                                running_step,
                                pick_hotkey,
                                live_cursor,
                                &mut action_capturing,
                            );
                        }
                    }
                });
            if action_capturing && self.key_capture != Some(KeyCaptureTarget::ActionKey) {
                self.set_key_capture(Some(KeyCaptureTarget::ActionKey));
            } else if !action_capturing && self.key_capture == Some(KeyCaptureTarget::ActionKey) {
                self.set_key_capture(None);
            }
            if config_changed {
                self.dirty = true;
            }

            ui.separator();

            // 3. 启停控制栏（全屏唯一主 CTA 按钮 + 可点击修改热键的键帽）
            self.show_control_bar(ui, running, toggle_hotkey, pick_hotkey);
            ui.separator();

            // 4. 底部实时状态栏
            self.show_status_bar(ui, running, live_cursor);
        });

        // 5. 模态弹窗（聚合设置 / 新建与重命名预设 / 删除确认）
        self.show_dialogs(ui);
    }
}

impl AutoClickerApp {
    fn show_top_bar(&mut self, ui: &mut Ui<'_>, running: bool) {
        let profile_options: Vec<(String, String)> = self
            .config
            .profiles
            .iter()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        let can_delete = self.config.profiles.len() > 1;
        let mut active_id = self.config.active_profile_id.clone();

        let mut open_create = false;
        let mut open_rename = false;
        let mut open_delete = false;
        let mut open_import = false;
        let mut open_export = false;
        let mut open_settings_clicked = false;

        ui.row()
            .w_fill()
            .px(16)
            .py(10)
            .gap(10)
            .items_center()
            .bg_surface()
            .children(|ui| {
                // 左侧：全局最高层级主导航
                let mut mode = self.config.active_profile().mode;
                let mode_changed = ui.row().disabled(running).children(|ui| {
                    ui.segmented(&mut mode).small().children(|group| {
                        group.item(AppMode::Quick, "快速连点");
                        group.item(AppMode::Macro, "宏序列");
                    })
                });
                if mode_changed {
                    self.config.active_profile_mut().mode = mode;
                    self.set_key_capture(None);
                    self.dirty = true;
                }

                ui.vertical_separator();

                // 中部：精简预设区（下拉框 + 保存 + ⋯ 更多操作菜单）
                if ui
                    .select(&mut active_id, &profile_options)
                    .w(170)
                    .small()
                    .disabled(running)
                    .tooltip("切换当前预设方案")
                    .changed()
                {
                    self.config.active_profile_id = active_id;
                    self.selected_step_idx = 0;
                    self.set_key_capture(None);
                    self.sync_hotkey_thread();
                }

                if ui
                    .button("保存")
                    .icon(IconName::Save)
                    .outline()
                    .small()
                    .tooltip(if self.dirty {
                        "有未保存修改，点击立即保存到本地"
                    } else {
                        "所有修改已保存"
                    })
                    .clicked()
                {
                    self.persist_config(true);
                }

                if self.dirty {
                    ui.badge("未保存").warning();
                }

                let more_trigger = ui
                    .button("更多预设操作")
                    .icon(IconName::More)
                    .icon_only()
                    .outline()
                    .small()
                    .tooltip("新建、重命名、导入/导出或删除预设")
                    .response();

                ui.dropdown_menu(&more_trigger).children(|ui| {
                    if ui
                        .menu_item("新建预设")
                        .icon(IconName::Plus)
                        .disabled(running)
                        .clicked()
                    {
                        open_create = true;
                    }
                    if ui
                        .menu_item("重命名当前预设")
                        .icon(IconName::Edit)
                        .disabled(running)
                        .clicked()
                    {
                        open_rename = true;
                    }
                    ui.menu_separator();
                    if ui
                        .menu_item("导入预设 (JSON)…")
                        .icon(IconName::UploadLine)
                        .disabled(running)
                        .clicked()
                    {
                        open_import = true;
                    }
                    if ui
                        .menu_item("导出当前预设 (JSON)…")
                        .icon(IconName::DownloadLine)
                        .clicked()
                    {
                        open_export = true;
                    }
                    ui.menu_separator();
                    if ui
                        .menu_item("删除当前预设")
                        .icon(IconName::Trash)
                        .danger()
                        .disabled(running || !can_delete)
                        .clicked()
                    {
                        open_delete = true;
                    }
                });

                ui.spacer();

                // 右侧：图钉图标置顶按钮 + 聚合设置按钮
                let pin_tip = if self.config.always_on_top {
                    "取消窗口置顶"
                } else {
                    "窗口置顶显示"
                };
                if ui
                    .toggle(&mut self.config.always_on_top, "置顶")
                    .icon(IconName::Pin)
                    .icon_only()
                    .outline()
                    .small()
                    .tooltip(pin_tip)
                    .changed()
                {
                    self.dirty = true;
                }

                if ui
                    .button("设置")
                    .icon(IconName::Gear)
                    .outline()
                    .small()
                    .disabled(running)
                    .tooltip("外观主题、全局热键与权限设置")
                    .clicked()
                {
                    open_settings_clicked = true;
                }
            });

        if open_create {
            self.profile_dialog_mode = ProfileNameMode::Create;
            self.profile_name_input = format!("方案 {}", self.config.profiles.len() + 1);
            ui.open_dialog(DIALOG_PROFILE_NAME);
        }
        if open_rename {
            self.profile_dialog_mode = ProfileNameMode::Rename;
            self.profile_name_input = self.config.active_profile().name.clone();
            ui.open_dialog(DIALOG_PROFILE_NAME);
        }
        if open_delete {
            ui.open_dialog(DIALOG_DELETE_PROFILE);
        }
        if open_import {
            ui.show_file_dialog(
                FILE_DIALOG_IMPORT,
                FileDialog::open_file()
                    .title("导入预设方案 JSON")
                    .filter("JSON 预设文件", &["json"]),
            );
        }
        if open_export {
            let default_name = format!("{}.json", self.config.active_profile().name);
            ui.show_file_dialog(
                FILE_DIALOG_EXPORT,
                FileDialog::save_file()
                    .title("导出当前预设方案")
                    .file_name(default_name)
                    .filter("JSON 预设文件", &["json"]),
            );
        }
        if open_settings_clicked {
            self.open_settings(ui);
        }
    }

    fn show_control_bar(
        &mut self,
        ui: &mut Ui<'_>,
        running: bool,
        toggle_hotkey: crate::model::key::HotkeyBinding,
        pick_hotkey: crate::model::key::HotkeyBinding,
    ) {
        let mut open_settings_clicked = false;

        ui.row()
            .w_fill()
            .px(16)
            .py(12)
            .gap(12)
            .items_center()
            .bg_surface()
            .children(|ui| {
                let mut trigger_mode = self.config.active_profile().trigger_mode;
                ui.text("触发方式").text_sm().truncate().muted();
                let trigger_changed = ui.row().disabled(running).children(|ui| {
                    ui.segmented(&mut trigger_mode).small().children(|group| {
                        group.item(TriggerMode::Toggle, "热键切换");
                        group.item(TriggerMode::Hold, "按住运行");
                    })
                });
                if trigger_changed {
                    self.config.active_profile_mut().trigger_mode = trigger_mode;
                    self.dirty = true;
                    self.sync_hotkey_thread();
                }

                // 可点击修改热键的快捷胶囊
                let (_, hk_resp) = ui
                    .row()
                    .px(8)
                    .py(4)
                    .gap(6)
                    .items_center()
                    .rounded_md()
                    .disabled(running)
                    .children_with_response(|ui| {
                        ui.kbd(toggle_hotkey.display_text());
                        ui.text(match trigger_mode {
                            TriggerMode::Toggle => "启停",
                            TriggerMode::Hold => "按住",
                        })
                        .text_sm()
                        .truncate()
                        .muted();
                        ui.kbd(pick_hotkey.display_text());
                        ui.text("取点").text_sm().truncate().muted();
                    });
                ui.tooltip_with(&hk_resp, "点击修改全局热键绑定");
                if hk_resp.clicked() && !running {
                    open_settings_clicked = true;
                }

                ui.spacer();

                let can_start = match self.config.active_profile().mode {
                    AppMode::Quick => true,
                    AppMode::Macro => self
                        .config
                        .active_profile()
                        .macro_steps
                        .iter()
                        .any(|s| s.enabled),
                };

                if running {
                    if ui
                        .button(format!("停止运行 ({})", toggle_hotkey.display_text()))
                        .icon(IconName::Stop)
                        .danger()
                        .large()
                        .clicked()
                    {
                        self.stop_running("手动点击停止");
                    }
                } else {
                    let start_btn = ui
                        .button(format!("开始运行 ({})", toggle_hotkey.display_text()))
                        .icon(IconName::Play)
                        .primary()
                        .large()
                        .disabled(!can_start);
                    let clicked = if !can_start {
                        start_btn
                            .tooltip("当前宏序列没有已启用的步骤，请先新增或启用步骤")
                            .clicked()
                    } else {
                        start_btn.clicked()
                    };
                    if clicked {
                        self.start_running();
                    }
                }
            });

        if open_settings_clicked {
            self.open_settings(ui);
        }
    }

    fn show_status_bar(&mut self, ui: &mut Ui<'_>, running: bool, live_cursor: (i32, i32)) {
        let cycles = self.runtime.cycle_count.load(Ordering::Relaxed);
        let actions = self.runtime.action_count.load(Ordering::Relaxed);
        let elapsed = self.runtime.elapsed_secs();
        let mm = elapsed / 60;
        let ss = elapsed % 60;
        let mode = self.config.active_profile().mode;

        ui.row()
            .w_fill()
            .px(16)
            .py(8)
            .gap(12)
            .items_center()
            .bg_muted()
            .children(|ui| {
                // 状态指示灯 + 胶囊
                ui.row().gap(6).items_center().children(|ui| {
                    ui.canvas(8, 8).paint(move |p| {
                        let color = if running {
                            p.theme().success
                        } else {
                            p.theme().muted_foreground.alpha(0.6)
                        };
                        p.rounded(cpui::Rect::new(0.0, 0.0, 8.0, 8.0), 4.0, color);
                    });
                    if running {
                        ui.badge("运行中").success();
                    } else {
                        ui.badge("待机中");
                    }
                });

                let count_text = match mode {
                    AppMode::Quick => format!("已执行: {cycles} 次"),
                    AppMode::Macro => format!("已完成: {cycles} 轮 ({actions} 动作)"),
                };
                ui.text(count_text)
                    .text_sm()
                    .tabular_nums(true)
                    .truncate()
                    .muted();
                ui.text(format!("耗时: {mm:02}:{ss:02}"))
                    .text_sm()
                    .tabular_nums(true)
                    .truncate()
                    .muted();
                ui.text(format!("坐标: ({}, {})", live_cursor.0, live_cursor.1))
                    .text_sm()
                    .tabular_nums(true)
                    .truncate()
                    .muted();

                ui.spacer();

                if self.is_elevated {
                    ui.badge("管理员权限")
                        .icon(IconName::ShieldCheck)
                        .success()
                        .tooltip("当前以管理员权限运行，可向高权限窗口及游戏正常发送模拟输入");
                } else {
                    ui.badge("普通权限")
                        .icon(IconName::Shield)
                        .warning()
                        .tooltip(
                            "若在部分高权限程序或全屏游戏中点击无效，请点击右侧「管理员重启」提权",
                        );
                    if ui
                        .button("管理员重启")
                        .link()
                        .small()
                        .tooltip("保存当前配置并以管理员身份重新启动")
                        .clicked()
                    {
                        self.trigger_admin_relaunch(ui);
                    }
                }
            });
    }

    fn trigger_admin_relaunch(&mut self, ui: &mut Ui<'_>) {
        self.stop_running("提权重启");
        let _ = save_config(&self.config_path, &self.config);
        match relaunch_as_admin() {
            Ok(()) => {
                self.engine.shutdown();
                self.hotkey.shutdown();
                ui.quit();
            }
            Err(err) => {
                self.push_toast(err, Tone::Warning);
            }
        }
    }

    fn show_dialogs(&mut self, ui: &mut Ui<'_>) {
        // 1. 聚合设置弹窗（主题 + 热键 + 权限）
        let mut theme_changed = false;
        let mut hotkey_slot = match self.key_capture {
            Some(KeyCaptureTarget::Hotkey(slot)) => Some(slot),
            _ => None,
        };
        let action = show_settings_dialog(
            ui,
            &mut self.config.theme,
            &mut theme_changed,
            &mut self.hotkey_draft,
            &mut hotkey_slot,
            self.is_elevated,
        );
        if theme_changed {
            self.dirty = true;
        }
        match hotkey_slot {
            Some(slot) if self.key_capture != Some(KeyCaptureTarget::Hotkey(slot)) => {
                self.set_key_capture(Some(KeyCaptureTarget::Hotkey(slot)));
            }
            None if matches!(self.key_capture, Some(KeyCaptureTarget::Hotkey(_))) => {
                self.set_key_capture(None);
            }
            _ => {}
        }
        match action {
            SettingsDialogAction::None => {}
            SettingsDialogAction::SaveHotkeys(new_hk) => {
                self.config.hotkeys = new_hk;
                self.settings_open = false;
                self.set_key_capture(None);
                self.dirty = true;
                self.sync_hotkey_thread();
                self.persist_config(false);
                self.push_toast("全局热键与设置已保存", Tone::Success);
            }
            SettingsDialogAction::Closed => {
                if self.settings_open {
                    self.settings_open = false;
                    self.set_key_capture(None);
                    self.sync_hotkey_thread();
                }
            }
            SettingsDialogAction::RelaunchAdmin => {
                self.settings_open = false;
                self.set_key_capture(None);
                ui.close_dialog(DIALOG_SETTINGS);
                self.trigger_admin_relaunch(ui);
            }
        }

        // 2. 新建/重命名预设弹窗
        if let Some(new_name) =
            show_profile_name_dialog(ui, self.profile_dialog_mode, &mut self.profile_name_input)
        {
            match self.profile_dialog_mode {
                ProfileNameMode::Create => {
                    let mut p = Profile::default_profile();
                    p.id = generate_profile_id();
                    p.name = new_name.clone();
                    self.config.active_profile_id = p.id.clone();
                    self.config.profiles.push(p);
                    self.selected_step_idx = 0;
                    self.dirty = true;
                    self.sync_hotkey_thread();
                    self.persist_config(false);
                    self.push_toast(format!("已创建预设「{new_name}」"), Tone::Success);
                }
                ProfileNameMode::Rename => {
                    self.config.active_profile_mut().name = new_name.clone();
                    self.dirty = true;
                    self.persist_config(false);
                    self.push_toast(format!("已重命名为「{new_name}」"), Tone::Success);
                }
            }
        }

        // 3. 删除预设确认弹窗
        let current_name = self.config.active_profile().name.clone();
        let confirmed_delete = ui
            .alert_dialog(
                DIALOG_DELETE_PROFILE,
                format!("删除预设「{current_name}」？"),
            )
            .description("删除后无法撤销，建议先导出备份。")
            .confirm("确认删除")
            .danger()
            .confirmed();
        if confirmed_delete && self.config.profiles.len() > 1 {
            let active_id = self.config.active_profile_id.clone();
            self.config.profiles.retain(|p| p.id != active_id);
            self.config.ensure_valid();
            self.selected_step_idx = 0;
            self.dirty = true;
            self.sync_hotkey_thread();
            self.persist_config(false);
            self.push_toast(format!("已删除预设「{current_name}」"), Tone::Warning);
        }
    }
}

fn apply_coord_to_action(action: &mut Action, x: i32, y: i32) -> bool {
    match action {
        Action::MouseButton { target, .. } | Action::MouseWheel { target, .. } => {
            *target = CoordTarget::Fixed { x, y };
            true
        }
        Action::MouseMove { x: ax, y: ay } => {
            *ax = x;
            *ay = y;
            true
        }
        _ => false,
    }
}

fn generate_profile_id() -> String {
    format!("profile_{:016x}", fastrand::u64(..))
}

#[cfg(test)]
mod visual_verify {
    use std::fs;
    use std::path::Path;

    use cpui::{Context, Offscreen};

    use super::*;
    use crate::model::action::{MouseActionKind, MouseButton};
    use crate::model::profile::StopCondition;
    use crate::ui::theme::build_themes;
    use crate::win32::input::InputBackend;

    #[derive(Default)]
    struct NoopBackend;

    impl InputBackend for NoopBackend {
        fn move_mouse(&self, _x: i32, _y: i32) -> Result<(), String> {
            Ok(())
        }
        fn mouse_down(&self, _button: MouseButton) -> Result<(), String> {
            Ok(())
        }
        fn mouse_up(&self, _button: MouseButton) -> Result<(), String> {
            Ok(())
        }
        fn mouse_wheel(&self, _delta: i32) -> Result<(), String> {
            Ok(())
        }
        fn key_down(&self, _key: crate::model::key::VirtualKey) -> Result<(), String> {
            Ok(())
        }
        fn key_up(&self, _key: crate::model::key::VirtualKey) -> Result<(), String> {
            Ok(())
        }
        fn type_unicode_text(&self, _text: &str) -> Result<(), String> {
            Ok(())
        }
    }

    fn make_preview_app(
        config: AppConfig,
        macro_loop_expanded: bool,
        dirty: bool,
        open_settings_on_start: bool,
    ) -> AutoClickerApp {
        let runtime = SharedRuntime::new();
        runtime.set_cursor(1280, 720);
        let (ui_events_tx, ui_events_rx) = channel::<UiEvent>();
        let waker_slot: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));
        let engine = EngineHandle::spawn_with_backend(
            Arc::new(NoopBackend),
            Arc::clone(&runtime),
            ui_events_tx.clone(),
            Arc::clone(&waker_slot),
        );
        let hotkey = HotkeyHandle::spawn_suspended(
            config.hotkeys,
            config.active_profile().trigger_mode,
            Arc::clone(&runtime),
            ui_events_tx,
            Arc::clone(&waker_slot),
        );

        AutoClickerApp {
            hotkey_draft: config.hotkeys,
            config,
            config_path: std::env::temp_dir().join("autoclicker_preview_unused.json"),
            runtime,
            engine,
            hotkey,
            ui_events_rx,
            waker_slot,
            is_elevated: false,
            hotkey_warning: None,
            selected_step_idx: 0,
            macro_loop_expanded,
            dirty,
            applied_theme: None,
            applied_topmost: Some(false),
            pending_toasts: Vec::new(),
            settings_open: open_settings_on_start,
            key_capture: None,
            capture_initial_pressed: Vec::new(),
            profile_dialog_mode: ProfileNameMode::Create,
            profile_name_input: String::new(),
        }
    }

    fn write_bmp(path: &Path, width: u32, height: u32, pixels: &[u32]) {
        let row_bytes = width * 4;
        let pixel_bytes = row_bytes * height;
        let file_size = 54 + pixel_bytes;
        let mut buf = Vec::with_capacity(file_size as usize);
        // BITMAPFILEHEADER (14 bytes)
        buf.extend_from_slice(b"BM");
        buf.extend_from_slice(&file_size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&54u32.to_le_bytes());
        // BITMAPINFOHEADER (40 bytes), negative height = top-down BGRA
        buf.extend_from_slice(&40u32.to_le_bytes());
        buf.extend_from_slice(&(width as i32).to_le_bytes());
        buf.extend_from_slice(&(-(height as i32)).to_le_bytes());
        buf.extend_from_slice(&1u16.to_le_bytes());
        buf.extend_from_slice(&32u16.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&pixel_bytes.to_le_bytes());
        buf.extend_from_slice(&2835u32.to_le_bytes());
        buf.extend_from_slice(&2835u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());

        for &argb in pixels {
            let b = (argb & 0xFF) as u8;
            let g = ((argb >> 8) & 0xFF) as u8;
            let r = ((argb >> 16) & 0xFF) as u8;
            let a = ((argb >> 24) & 0xFF) as u8;
            buf.extend_from_slice(&[b, g, r, a]);
        }
        fs::write(path, buf).expect("write bmp");
    }

    fn render_case(
        out_dir: &Path,
        name: &str,
        width: f32,
        height: f32,
        mut app: AutoClickerApp,
        open_settings: bool,
    ) {
        let (light, dark) = build_themes();
        let initial_theme = match app.config.theme {
            ThemeChoice::Dark => dark,
            ThemeChoice::Light | ThemeChoice::System => light,
        };
        let mut ctx = Context::new(initial_theme);
        ctx.set_themes(light, dark);
        ctx.set_locale(cpui::Locale::zh_cn());
        let mut target = Offscreen::new(width, height, 1.0).expect("offscreen");

        if open_settings {
            struct OpenSettingsWrap(AutoClickerApp, bool);
            impl App for OpenSettingsWrap {
                fn ui(&mut self, ui: &mut Ui<'_>) {
                    if !self.1 {
                        self.1 = true;
                        ui.open_dialog(DIALOG_SETTINGS);
                    }
                    self.0.ui(ui);
                }
            }
            let mut wrapped = OpenSettingsWrap(app, false);
            for _ in 0..4 {
                ctx.frame(&mut target, &mut wrapped);
            }
            let snap = target.snapshot();
            assert_eq!((snap.width, snap.height), (width as u32, height as u32));
            write_bmp(
                &out_dir.join(format!("{name}.bmp")),
                snap.width,
                snap.height,
                &snap.pixels,
            );
            wrapped.0.engine.shutdown();
            wrapped.0.hotkey.shutdown();
            return;
        }

        for _ in 0..3 {
            ctx.frame(&mut target, &mut app);
        }
        let snap = target.snapshot();
        assert_eq!((snap.width, snap.height), (width as u32, height as u32));
        write_bmp(
            &out_dir.join(format!("{name}.bmp")),
            snap.width,
            snap.height,
            &snap.pixels,
        );
        app.engine.shutdown();
        app.hotkey.shutdown();
    }

    #[test]
    fn render_ui_snapshots_when_requested() {
        let Ok(dir) = std::env::var("AUTOCLICKER_DUMP_SNAPSHOTS") else {
            return;
        };
        let out_dir = PathBuf::from(dir);
        fs::create_dir_all(&out_dir).expect("create snapshot dir");

        // 1. 浅色 · 快速连点（固定坐标 + 指定次数）
        let mut c1 = AppConfig {
            theme: ThemeChoice::Light,
            ..Default::default()
        };
        c1.active_profile_mut().quick.action = Action::MouseButton {
            button: MouseButton::Left,
            kind: MouseActionKind::Click,
            target: CoordTarget::Fixed { x: 1280, y: 720 },
        };
        c1.active_profile_mut().stop_condition = StopCondition::MaxCount(100);
        render_case(
            &out_dir,
            "01_quick_light_960x660",
            960.0,
            660.0,
            make_preview_app(c1, false, true, false),
            false,
        );

        // 2. 深色 · 快速连点（检查纯白主色文字、分段控制器与未保存琥珀胶囊）
        let mut c2 = AppConfig {
            theme: ThemeChoice::Dark,
            ..Default::default()
        };
        c2.active_profile_mut().quick.interval_ms = 500;
        c2.active_profile_mut().stop_condition = StopCondition::MaxCount(100);
        render_case(
            &out_dir,
            "02_quick_dark_960x660",
            960.0,
            660.0,
            make_preview_app(c2, false, true, false),
            false,
        );

        // 3. 浅色 · 宏序列空态（检查 16px 对齐、禁用开始运行、无孤字折行）
        let mut c3 = AppConfig {
            theme: ThemeChoice::Light,
            ..Default::default()
        };
        c3.active_profile_mut().mode = AppMode::Macro;
        c3.active_profile_mut().macro_steps.clear();
        c3.active_profile_mut().stop_condition = StopCondition::MaxCount(100);
        render_case(
            &out_dir,
            "03_macro_empty_light_960x660",
            960.0,
            660.0,
            make_preview_app(c3, false, true, false),
            false,
        );

        // 4. 深色 · 宏序列有步骤 + 固定坐标 + 折叠摘要胶囊
        let mut c4 = AppConfig {
            theme: ThemeChoice::Dark,
            ..Default::default()
        };
        c4.active_profile_mut().mode = AppMode::Macro;
        c4.active_profile_mut().stop_condition = StopCondition::MaxCount(100);
        c4.active_profile_mut().macro_steps[0].action = Action::MouseButton {
            button: MouseButton::Left,
            kind: MouseActionKind::Click,
            target: CoordTarget::Fixed { x: 960, y: 540 },
        };
        render_case(
            &out_dir,
            "04_macro_steps_dark_960x660",
            960.0,
            660.0,
            make_preview_app(c4, false, true, false),
            false,
        );

        // 5. 最小窗口 800x560 · 深色 · 宏序列最高展开态（固定坐标 + 宏循环展开 + 指定轮次）
        let mut c5 = AppConfig {
            theme: ThemeChoice::Dark,
            ..Default::default()
        };
        c5.active_profile_mut().mode = AppMode::Macro;
        c5.active_profile_mut().stop_condition = StopCondition::MaxCount(100);
        c5.active_profile_mut().macro_steps[0].action = Action::MouseButton {
            button: MouseButton::Left,
            kind: MouseActionKind::Click,
            target: CoordTarget::Fixed { x: 960, y: 540 },
        };
        render_case(
            &out_dir,
            "05_macro_max_expanded_800x560",
            800.0,
            560.0,
            make_preview_app(c5, true, false, false),
            false,
        );

        // 6. 深色 · 设置弹窗（含热键录入按钮）
        let c6 = AppConfig {
            theme: ThemeChoice::Dark,
            ..Default::default()
        };
        render_case(
            &out_dir,
            "06_settings_dark_960x660",
            960.0,
            660.0,
            make_preview_app(c6, false, false, true),
            true,
        );

        // 7. 深色 · 键盘按键录入态（快速连点 KeyTap）
        let mut c7 = AppConfig {
            theme: ThemeChoice::Dark,
            ..Default::default()
        };
        c7.active_profile_mut().quick.action = Action::KeyTap {
            key: VirtualKey::C,
            modifiers: Modifiers {
                ctrl: true,
                shift: false,
                alt: false,
                win: false,
            },
        };
        let mut app7 = make_preview_app(c7, false, true, false);
        app7.key_capture = Some(KeyCaptureTarget::ActionKey);
        render_case(
            &out_dir,
            "07_key_capture_dark_960x660",
            960.0,
            660.0,
            app7,
            false,
        );
    }
}
