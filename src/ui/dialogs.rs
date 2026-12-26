use cpui::{IconName, Ui};

use crate::model::key::{HotkeyBinding, VirtualKey};
use crate::model::profile::{HotkeyConfig, ThemeChoice};

pub const DIALOG_SETTINGS: &str = "settings_dialog";
pub const DIALOG_PROFILE_NAME: &str = "profile_name_dialog";
pub const DIALOG_DELETE_PROFILE: &str = "delete_profile_dialog";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileNameMode {
    Create,
    Rename,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyCaptureSlot {
    Toggle,
    PickCoord,
}

/// 全局设置弹窗（外观主题 + 全局热键 + 权限）的返回动作。
pub enum SettingsDialogAction {
    None,
    SaveHotkeys(HotkeyConfig),
    Closed,
    RelaunchAdmin,
}

/// 渲染聚合后的全局设置弹窗（主题、全局热键与 Windows 权限管理）。
pub fn show_settings_dialog(
    ui: &mut Ui<'_>,
    theme: &mut ThemeChoice,
    theme_changed: &mut bool,
    draft: &mut HotkeyConfig,
    capturing_slot: &mut Option<HotkeyCaptureSlot>,
    is_elevated: bool,
) -> SettingsDialogAction {
    let mut action = SettingsDialogAction::None;

    ui.dialog(DIALOG_SETTINGS).title("设置").children(|ui| {
        ui.column().w_fill().gap(14).children(|ui| {
            // 1. 外观主题设置
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("外观主题").w(72).truncate().font_medium();
                let changed = ui.segmented(theme).small().children(|group| {
                    group.item(ThemeChoice::System, "跟随系统");
                    group.item(ThemeChoice::Light, "浅色");
                    group.item(ThemeChoice::Dark, "深色");
                });
                if changed {
                    *theme_changed = true;
                }
            });

            ui.separator();

            // 2. 全局热键设置
            ui.column().w_fill().gap(8).children(|ui| {
                ui.text("全局热键").font_bold();
                ui.text("设置弹窗打开期间已自动暂停热键响应，防止修改时误触发连点。")
                    .text_sm()
                    .muted();

                ui.column()
                    .w_fill()
                    .p(12)
                    .gap(8)
                    .bg_muted()
                    .rounded_md()
                    .children(|ui| {
                        let recording = *capturing_slot == Some(HotkeyCaptureSlot::Toggle);
                        ui.row().w_fill().gap(8).items_center().children(|ui| {
                            ui.text("启停 / 按住触发热键").font_medium();
                            ui.spacer();
                            ui.kbd(draft.toggle.display_text());
                            let btn = ui
                                .button(if recording { "请按键…" } else { "录入" })
                                .icon(IconName::Keyboard)
                                .small();
                            let clicked = if recording {
                                btn.primary().tooltip("再次点击或按 Esc 取消录入").clicked()
                            } else {
                                btn.outline()
                                    .tooltip("点击后直接按下目标热键或组合键")
                                    .clicked()
                            };
                            if clicked {
                                *capturing_slot = if recording {
                                    None
                                } else {
                                    Some(HotkeyCaptureSlot::Toggle)
                                };
                            }
                        });
                        show_hotkey_row(ui, &mut draft.toggle, recording);
                    });

                ui.column()
                    .w_fill()
                    .p(12)
                    .gap(8)
                    .bg_muted()
                    .rounded_md()
                    .children(|ui| {
                        let recording = *capturing_slot == Some(HotkeyCaptureSlot::PickCoord);
                        ui.row().w_fill().gap(8).items_center().children(|ui| {
                            ui.text("全局屏幕坐标取点热键").font_medium();
                            ui.spacer();
                            ui.kbd(draft.pick_coord.display_text());
                            let btn = ui
                                .button(if recording { "请按键…" } else { "录入" })
                                .icon(IconName::Keyboard)
                                .small();
                            let clicked = if recording {
                                btn.primary().tooltip("再次点击或按 Esc 取消录入").clicked()
                            } else {
                                btn.outline()
                                    .tooltip("点击后直接按下目标热键或组合键")
                                    .clicked()
                            };
                            if clicked {
                                *capturing_slot = if recording {
                                    None
                                } else {
                                    Some(HotkeyCaptureSlot::PickCoord)
                                };
                            }
                        });
                        show_hotkey_row(ui, &mut draft.pick_coord, recording);
                    });

                if capturing_slot.is_some() {
                    ui.row().w_fill().gap(8).items_center().children(|ui| {
                        ui.badge("等待热键输入").primary();
                        ui.text("请直接按下目标按键或组合键（按 Esc 取消）")
                            .text_sm()
                            .truncate()
                            .muted();
                    });
                }

                let conflict = draft.toggle == draft.pick_coord;
                if conflict {
                    ui.alert("启停热键与取点热键不能设为同一个按键。").danger();
                }
            });

            ui.separator();

            // 3. Windows 权限管理
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                if is_elevated {
                    ui.badge("管理员权限").icon(IconName::ShieldCheck).success();
                    ui.text("可向高权限窗口与全屏/无边框游戏发送输入")
                        .text_sm()
                        .muted();
                } else {
                    ui.badge("普通权限").icon(IconName::Shield).warning();
                    ui.text("部分高权限程序或游戏可能需要提权")
                        .text_sm()
                        .muted();
                    ui.spacer();
                    if ui.button("管理员重启").outline().small().clicked() {
                        action = SettingsDialogAction::RelaunchAdmin;
                    }
                }
            });

            let conflict = draft.toggle == draft.pick_coord;
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if ui.button("恢复默认热键").ghost().small().clicked() {
                    *draft = HotkeyConfig::default();
                }
                ui.spacer();
                if ui.button("取消").outline().clicked() {
                    ui.close_dialog(DIALOG_SETTINGS);
                    action = SettingsDialogAction::Closed;
                }
                if ui.button("保存热键").primary().disabled(conflict).clicked() {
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

fn show_hotkey_row(ui: &mut Ui<'_>, binding: &mut HotkeyBinding, disabled: bool) {
    ui.row()
        .w_fill()
        .gap(10)
        .items_center()
        .disabled(disabled)
        .children(|ui| {
            ui.checkbox(&mut binding.modifiers.ctrl, "Ctrl");
            ui.checkbox(&mut binding.modifiers.shift, "Shift");
            ui.checkbox(&mut binding.modifiers.alt, "Alt");
            ui.checkbox(&mut binding.modifiers.win, "Win");
            ui.spacer();
            ui.select(&mut binding.key, VirtualKey::HOTKEY_OPTIONS)
                .small()
                .w(110);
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
