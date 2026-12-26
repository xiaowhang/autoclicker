use cpui::{Scrollbar, Ui};

use crate::model::key::HotkeyBinding;
use crate::model::profile::Profile;
use crate::ui::action_editor::{show_action_editor, show_stop_condition};

const LABEL_W: f32 = 72.0;

/// 快速连点主面板，返回配置是否修改。
pub fn show_quick_panel(
    ui: &mut Ui<'_>,
    profile: &mut Profile,
    pick_hotkey: HotkeyBinding,
    live_cursor: (i32, i32),
    capturing_key: &mut bool,
) -> bool {
    let mut changed = false;

    ui.scroll()
        .fill()
        .scrollbar(Scrollbar::Auto)
        .children(|ui| {
            ui.column().w_fill().p(16).gap(14).children(|ui| {
                // 卡片 1：动作定义
                ui.column()
                    .w_fill()
                    .p(16)
                    .gap(12)
                    .bg_surface()
                    .bordered()
                    .rounded_lg()
                    .children(|ui| {
                        ui.row().w_fill().items_center().gap(8).children(|ui| {
                            ui.heading("单动作连点设置");
                            ui.spacer();
                            ui.badge(profile.quick.action.summary());
                        });
                        ui.separator();
                        changed |= show_action_editor(
                            ui,
                            &mut profile.quick.action,
                            true,
                            pick_hotkey,
                            live_cursor,
                            capturing_key,
                        );
                    });

                // 卡片 2：节拍与停止条件
                ui.column()
                    .w_fill()
                    .p(16)
                    .gap(12)
                    .bg_surface()
                    .bordered()
                    .rounded_lg()
                    .children(|ui| {
                        ui.heading("节拍与停止条件");
                        ui.separator();

                        ui.row().w_fill().gap(8).items_center().children(|ui| {
                            ui.text("点击间隔").w(LABEL_W).truncate().muted();
                            if ui
                                .number_input(&mut profile.quick.interval_ms, 1..=3_600_000)
                                .step(10)
                                .small()
                                .w(82)
                                .changed()
                            {
                                changed = true;
                            }
                            ui.text("ms").text_sm().truncate().muted();

                            ui.text("随机抖动 ±").ml(12).truncate().muted();
                            if ui
                                .number_input(&mut profile.quick.jitter_ms, 0..=600_000)
                                .step(5)
                                .small()
                                .w(76)
                                .changed()
                            {
                                changed = true;
                            }
                            ui.text("ms").text_sm().truncate().muted();
                        });

                        // 快捷节拍预设按钮
                        ui.row().w_fill().gap(8).items_center().children(|ui| {
                            ui.text("快捷间隔").w(LABEL_W).truncate().muted();
                            for (ms, label) in [
                                (10_u64, "极速 10ms"),
                                (50, "高速 50ms"),
                                (100, "常用 100ms"),
                                (500, "0.5 秒"),
                                (1000, "1 秒"),
                            ] {
                                let active = profile.quick.interval_ms == ms;
                                let btn = ui.button(label).small();
                                let clicked = if active {
                                    btn.primary().clicked()
                                } else {
                                    btn.outline().clicked()
                                };
                                if clicked {
                                    profile.quick.interval_ms = ms;
                                    changed = true;
                                }
                            }
                        });

                        changed |=
                            show_stop_condition(ui, &mut profile.stop_condition, "指定次数", "次");
                    });
            });
        });

    changed
}
