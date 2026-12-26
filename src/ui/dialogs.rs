use cpui::Ui;

use crate::model::key::{HotkeyBinding, VirtualKey};
use crate::model::profile::HotkeyConfig;

pub const DIALOG_SETTINGS: &str = "settings_dialog";
pub const DIALOG_PROFILE_NAME: &str = "profile_name_dialog";
pub const DIALOG_DELETE_PROFILE: &str = "delete_profile_dialog";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileNameMode {
    Create,
    Rename,
}

/// 热键与权限设置弹窗的返回动作。
pub enum SettingsDialogAction {
    None,
    SaveHotkeys(HotkeyConfig),
    Closed,
    RelaunchAdmin,
}

/// 渲染热键与权限设置弹窗。
pub fn show_settings_dialog(
    ui: &mut Ui<'_>,
    draft: &mut HotkeyConfig,
    is_elevated: bool,
) -> SettingsDialogAction {
    let mut action = SettingsDialogAction::None;

    ui.dialog(DIALOG_SETTINGS)
        .title("全局热键与权限设置")
        .children(|ui| {
            ui.column().w_fill().gap(14).children(|ui| {
                ui.text("弹窗打开期间已自动暂停全局热键响应，防止修改时误触发连点。")
                    .text_sm()
                    .muted();

                // 启停热键
                ui.column()
                    .w_fill()
                    .p(12)
                    .gap(8)
                    .bg_muted()
                    .rounded_md()
                    .children(|ui| {
                        ui.row().w_fill().items_center().children(|ui| {
                            ui.text("启停 / 按住触发热键").font_bold();
                            ui.spacer();
                            ui.kbd(draft.toggle.display_text());
                        });
                        show_hotkey_row(ui, &mut draft.toggle);
                    });

                // 取点热键
                ui.column()
                    .w_fill()
                    .p(12)
                    .gap(8)
                    .bg_muted()
                    .rounded_md()
                    .children(|ui| {
                        ui.row().w_fill().items_center().children(|ui| {
                            ui.text("全局屏幕坐标取点热键").font_bold();
                            ui.spacer();
                            ui.kbd(draft.pick_coord.display_text());
                        });
                        show_hotkey_row(ui, &mut draft.pick_coord);
                    });

                let conflict = draft.toggle == draft.pick_coord;
                if conflict {
                    ui.alert("启停热键与取点热键不能设为同一个按键。").danger();
                }

                ui.separator();

                // Windows 权限说明与一键提权
                ui.row().w_fill().gap(10).items_center().children(|ui| {
                    if is_elevated {
                        ui.badge("当前已处于管理员权限").success();
                        ui.text("可向高权限窗口与全屏/无边框游戏发送输入")
                            .text_sm()
                            .muted();
                    } else {
                        ui.badge("普通用户权限").warning();
                        ui.spacer();
                        if ui.button("以管理员身份重启").outline().small().clicked() {
                            action = SettingsDialogAction::RelaunchAdmin;
                        }
                    }
                });

                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    if ui.button("恢复默认 (F6 / F8)").ghost().clicked() {
                        *draft = HotkeyConfig::default();
                    }
                    ui.spacer();
                    if ui.button("取消").outline().clicked() {
                        ui.close_dialog(DIALOG_SETTINGS);
                        action = SettingsDialogAction::Closed;
                    }
                    if ui
                        .button("保存并生效")
                        .primary()
                        .disabled(conflict)
                        .clicked()
                    {
                        ui.close_dialog(DIALOG_SETTINGS);
                        action = SettingsDialogAction::SaveHotkeys(*draft);
                    }
                });
            });
        });

    if ui.dialog_dismissed(DIALOG_SETTINGS) {
        action = SettingsDialogAction::Closed;
    }

    action
}

fn show_hotkey_row(ui: &mut Ui<'_>, binding: &mut HotkeyBinding) {
    ui.row().w_fill().gap(10).items_center().children(|ui| {
        ui.checkbox(&mut binding.modifiers.ctrl, "Ctrl");
        ui.checkbox(&mut binding.modifiers.shift, "Shift");
        ui.checkbox(&mut binding.modifiers.alt, "Alt");
        ui.checkbox(&mut binding.modifiers.win, "Win");
        ui.spacer();
        ui.select(&mut binding.key, VirtualKey::HOTKEY_OPTIONS)
            .w(120);
    });
}

/// 渲染新建/重命名预设弹窗，提交时返回去除空白后的新名称。
pub fn show_profile_name_dialog(
    ui: &mut Ui<'_>,
    mode: ProfileNameMode,
    input: &mut String,
) -> Option<String> {
    let mut submitted: Option<String> = None;
    let (title, confirm_label) = match mode {
        ProfileNameMode::Create => ("新建预设方案", "创建"),
        ProfileNameMode::Rename => ("重命名预设方案", "确认重命名"),
    };

    ui.dialog(DIALOG_PROFILE_NAME).title(title).children(|ui| {
        ui.column().w_fill().gap(12).children(|ui| {
            let enter = ui
                .text_input(input)
                .placeholder("输入预设名称，如：游戏日常挂机")
                .autofocus()
                .submitted();
            let valid = !input.trim().is_empty();
            ui.row().w_fill().gap(8).justify_end().children(|ui| {
                if ui.button("取消").outline().clicked() {
                    ui.close_dialog(DIALOG_PROFILE_NAME);
                }
                if ui
                    .button(confirm_label)
                    .primary()
                    .disabled(!valid)
                    .clicked()
                    || (enter && valid)
                {
                    submitted = Some(input.trim().to_owned());
                    ui.close_dialog(DIALOG_PROFILE_NAME);
                }
            });
        });
    });

    submitted
}
