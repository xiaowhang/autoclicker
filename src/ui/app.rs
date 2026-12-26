use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpui::{App, AppControl, Appearance, FileDialog, Tone, Ui, Waker, Window};

use crate::engine::runner::EngineHandle;
use crate::model::action::{Action, CoordTarget};
use crate::model::profile::{AppConfig, AppMode, HotkeyConfig, Profile, ThemeChoice, TriggerMode};
use crate::model::runtime::{SharedRuntime, UiEvent};
use crate::storage::config::{
    default_config_path, export_profile, import_profiles, load_config, save_config,
};
use crate::ui::dialogs::{
    DIALOG_DELETE_PROFILE, DIALOG_PROFILE_NAME, DIALOG_SETTINGS, ProfileNameMode,
    SettingsDialogAction, show_profile_name_dialog, show_settings_dialog,
};
use crate::ui::macro_panel::show_macro_panel;
use crate::ui::quick_panel::show_quick_panel;
use crate::win32::elevation::{is_elevated, relaunch_as_admin};
use crate::win32::hotkey::HotkeyHandle;

const FILE_DIALOG_IMPORT: &str = "import_profile_json";
const FILE_DIALOG_EXPORT: &str = "export_profile_json";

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
    dirty: bool,
    applied_theme: Option<ThemeChoice>,
    applied_topmost: Option<bool>,
    pending_toasts: Vec<PendingToast>,

    // 弹窗草稿状态
    hotkey_draft: HotkeyConfig,
    settings_open: bool,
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
            dirty: false,
            applied_theme: None,
            applied_topmost: None,
            pending_toasts,
            settings_open: false,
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
        self.hotkey
            .update(self.config.hotkeys, trigger_mode, self.settings_open);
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

    /// 全局热键 F8 取点：写入当前编辑的固定坐标字段（若处于跟随鼠标模式则自动切换为固定坐标）。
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
            // 1. 顶部工具栏：模式切换 + 预设管理 + 主题/置顶/热键设置
            self.show_top_bar(ui, running);
            ui.separator();

            // 可选警告条（热键冲突时显示）
            if let Some(warning) = self.hotkey_warning.clone() {
                ui.row().w_fill().px(14).pt(10).children(|ui| {
                    ui.alert(warning).warning();
                });
            }

            // 2. 主内容区（运行期间禁止修改动作以防运行态错乱）
            let mut config_changed = false;
            ui.column().fill().disabled(running).children(|ui| {
                let active_mode = self.config.active_profile().mode;
                match active_mode {
                    AppMode::Quick => {
                        let profile = self.config.active_profile_mut();
                        config_changed |= show_quick_panel(ui, profile, pick_hotkey, live_cursor);
                    }
                    AppMode::Macro => {
                        let profile = self.config.active_profile_mut();
                        config_changed |= show_macro_panel(
                            ui,
                            profile,
                            &mut self.selected_step_idx,
                            running_step,
                            pick_hotkey,
                            live_cursor,
                        );
                    }
                }
            });
            if config_changed {
                self.dirty = true;
            }

            ui.separator();

            // 3. 启停控制栏
            self.show_control_bar(ui, running, toggle_hotkey, pick_hotkey);
            ui.separator();

            // 4. 底部实时状态栏
            self.show_status_bar(ui, running, live_cursor);
        });

        // 5. 模态弹窗（热键设置 / 新建与重命名预设 / 删除确认）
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

        ui.row()
            .w_fill()
            .px(14)
            .py(10)
            .gap(10)
            .items_center()
            .bg_surface()
            .children(|ui| {
                // 模式切换
                let mut mode = self.config.active_profile().mode;
                let mode_changed = ui.row().disabled(running).children(|ui| {
                    ui.segmented(&mut mode).small().children(|group| {
                        group.item(AppMode::Quick, "快速连点");
                        group.item(AppMode::Macro, "宏序列");
                    })
                });
                if mode_changed {
                    self.config.active_profile_mut().mode = mode;
                    self.dirty = true;
                }

                ui.vertical_separator();

                // 预设切换与管理
                ui.text("预设").text_sm().muted();
                if ui
                    .select(&mut active_id, &profile_options)
                    .w(150)
                    .small()
                    .disabled(running)
                    .changed()
                {
                    self.config.active_profile_id = active_id;
                    self.selected_step_idx = 0;
                    self.sync_hotkey_thread();
                }

                let save_label = if self.dirty { "保存*" } else { "保存" };
                if ui
                    .button(save_label)
                    .outline()
                    .small()
                    .tooltip("保存全部预设和配置到本地")
                    .clicked()
                {
                    self.persist_config(true);
                }
                if ui
                    .button("+")
                    .outline()
                    .small()
                    .disabled(running)
                    .tooltip("新建预设方案")
                    .clicked()
                {
                    self.profile_dialog_mode = ProfileNameMode::Create;
                    self.profile_name_input = format!("方案 {}", self.config.profiles.len() + 1);
                    ui.open_dialog(DIALOG_PROFILE_NAME);
                }
                if ui
                    .button("重命名")
                    .ghost()
                    .small()
                    .disabled(running)
                    .clicked()
                {
                    self.profile_dialog_mode = ProfileNameMode::Rename;
                    self.profile_name_input = self.config.active_profile().name.clone();
                    ui.open_dialog(DIALOG_PROFILE_NAME);
                }
                if ui
                    .button("删除")
                    .ghost()
                    .small()
                    .disabled(running || !can_delete)
                    .clicked()
                {
                    ui.open_dialog(DIALOG_DELETE_PROFILE);
                }
                if ui
                    .button("导入")
                    .ghost()
                    .small()
                    .disabled(running)
                    .clicked()
                {
                    ui.show_file_dialog(
                        FILE_DIALOG_IMPORT,
                        FileDialog::open_file()
                            .title("导入预设方案 JSON")
                            .filter("JSON 预设文件", &["json"]),
                    );
                }
                if ui.button("导出").ghost().small().clicked() {
                    let default_name = format!("{}.json", self.config.active_profile().name);
                    ui.show_file_dialog(
                        FILE_DIALOG_EXPORT,
                        FileDialog::save_file()
                            .title("导出当前预设方案")
                            .file_name(default_name)
                            .filter("JSON 预设文件", &["json"]),
                    );
                }

                ui.spacer();

                // 置顶开关、主题与热键设置
                if ui
                    .switch(&mut self.config.always_on_top, "置顶")
                    .tooltip("保持窗口始终显示在其他窗口最前端")
                    .changed()
                {
                    self.dirty = true;
                }
                if ui
                    .select(&mut self.config.theme, ThemeChoice::OPTIONS)
                    .w(96)
                    .small()
                    .changed()
                {
                    self.dirty = true;
                }
                if ui
                    .button("热键设置")
                    .outline()
                    .small()
                    .disabled(running)
                    .clicked()
                {
                    self.hotkey_draft = self.config.hotkeys;
                    self.settings_open = true;
                    self.sync_hotkey_thread();
                    ui.open_dialog(DIALOG_SETTINGS);
                }
            });
    }

    fn show_control_bar(
        &mut self,
        ui: &mut Ui<'_>,
        running: bool,
        toggle_hotkey: crate::model::key::HotkeyBinding,
        pick_hotkey: crate::model::key::HotkeyBinding,
    ) {
        ui.row()
            .w_fill()
            .px(16)
            .py(12)
            .gap(14)
            .items_center()
            .bg_surface()
            .children(|ui| {
                let mut trigger_mode = self.config.active_profile().trigger_mode;
                ui.text("触发方式").text_sm().muted();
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

                ui.row().gap(6).items_center().children(|ui| {
                    ui.kbd(toggle_hotkey.display_text());
                    ui.text(match trigger_mode {
                        TriggerMode::Toggle => "启停",
                        TriggerMode::Hold => "按住运行",
                    })
                    .text_sm()
                    .muted();
                    ui.kbd(pick_hotkey.display_text());
                    ui.text("取点").text_sm().muted();
                });

                ui.spacer();

                if running {
                    if ui
                        .button(format!("■ 停止运行 ({})", toggle_hotkey.display_text()))
                        .danger()
                        .large()
                        .clicked()
                    {
                        self.stop_running("手动点击停止");
                    }
                } else if ui
                    .button(format!("▶ 开始运行 ({})", toggle_hotkey.display_text()))
                    .primary()
                    .large()
                    .clicked()
                {
                    self.start_running();
                }
            });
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
            .px(14)
            .py(8)
            .gap(12)
            .items_center()
            .bg_muted()
            .children(|ui| {
                if running {
                    ui.badge("运行中").success();
                } else {
                    ui.badge("待机中");
                }

                let count_text = match mode {
                    AppMode::Quick => format!("已执行: {cycles} 次"),
                    AppMode::Macro => format!("已完成: {cycles} 轮 ({actions} 动作)"),
                };
                ui.text(count_text).text_sm().muted();
                ui.text(format!("耗时: {mm:02}:{ss:02}")).text_sm().muted();
                ui.text(format!("鼠标坐标: ({}, {})", live_cursor.0, live_cursor.1))
                    .text_sm()
                    .muted();

                ui.spacer();

                if self.is_elevated {
                    ui.badge("管理员权限").success();
                } else {
                    ui.badge("普通权限").warning();
                    if ui
                        .button("管理员重启")
                        .link()
                        .small()
                        .tooltip("若目标游戏或高权限窗口无法响应模拟点击，请使用管理员权限重启")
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
        // 1. 热键与权限设置弹窗
        match show_settings_dialog(ui, &mut self.hotkey_draft, self.is_elevated) {
            SettingsDialogAction::None => {}
            SettingsDialogAction::SaveHotkeys(new_hk) => {
                self.config.hotkeys = new_hk;
                self.settings_open = false;
                self.dirty = true;
                self.sync_hotkey_thread();
                self.persist_config(false);
                self.push_toast("全局热键已更新", Tone::Success);
            }
            SettingsDialogAction::Closed => {
                if self.settings_open {
                    self.settings_open = false;
                    self.sync_hotkey_thread();
                }
            }
            SettingsDialogAction::RelaunchAdmin => {
                self.settings_open = false;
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
