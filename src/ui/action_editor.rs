use cpui::Ui;

use crate::model::action::{Action, ActionKind, CoordTarget, MouseActionKind, MouseButton};
use crate::model::key::{HotkeyBinding, VirtualKey};
use crate::model::profile::{StopCondition, StopConditionKind};

/// 绘制可复用的动作编辑器，返回配置是否发生变更。
pub fn show_action_editor(
    ui: &mut Ui<'_>,
    action: &mut Action,
    quick_mode: bool,
    pick_hotkey: HotkeyBinding,
    live_cursor: (i32, i32),
) -> bool {
    let mut changed = false;

    let mut kind = action.kind();
    let kind_options = if quick_mode {
        ActionKind::QUICK_OPTIONS
    } else {
        ActionKind::ALL_OPTIONS
    };

    ui.row().w_fill().gap(10).items_center().children(|ui| {
        ui.text("动作类型").w(76).muted();
        if ui.select(&mut kind, kind_options).w(220).changed() {
            *action = Action::default_for_kind(kind);
            changed = true;
        }
    });

    match action {
        Action::MouseButton {
            button,
            kind,
            target,
        } => {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text("鼠标按键").w(76).muted();
                if ui.select(button, MouseButton::OPTIONS).w(140).changed() {
                    changed = true;
                }
                if ui.select(kind, MouseActionKind::OPTIONS).w(140).changed() {
                    changed = true;
                }
            });
            changed |= show_coord_target(ui, target, pick_hotkey, live_cursor);
        }
        Action::MouseMove { x, y } => {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text("目标坐标").w(76).muted();
                ui.text("X").muted();
                if ui.number_input(x, -16384..=16384).w(110).changed() {
                    changed = true;
                }
                ui.text("Y").muted();
                if ui.number_input(y, -16384..=16384).w(110).changed() {
                    changed = true;
                }
                if ui
                    .button("填入当前")
                    .outline()
                    .small()
                    .tooltip(format!(
                        "也随时可按 {} 全局取点",
                        pick_hotkey.display_text()
                    ))
                    .clicked()
                {
                    *x = live_cursor.0;
                    *y = live_cursor.1;
                    changed = true;
                }
            });
            ui.row().w_fill().gap(6).items_center().children(|ui| {
                ui.text("").w(76);
                ui.text("提示：将鼠标移到屏幕目标点后按").text_sm().muted();
                ui.kbd(pick_hotkey.display_text());
                ui.text("即可自动捕获坐标").text_sm().muted();
            });
        }
        Action::MouseWheel { delta, target } => {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text("滚动格数").w(76).muted();
                if ui.number_input(delta, -50..=50).w(130).changed() {
                    changed = true;
                }
                ui.text("正值向上滚，负值向下滚").text_sm().muted();
            });
            changed |= show_coord_target(ui, target, pick_hotkey, live_cursor);
        }
        Action::KeyTap { key, modifiers } => {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text("目标按键").w(76).muted();
                if ui.select(key, VirtualKey::ALL_OPTIONS).w(200).changed() {
                    changed = true;
                }
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("组合修饰").w(76).muted();
                if ui.checkbox(&mut modifiers.ctrl, "Ctrl").changed() {
                    changed = true;
                }
                if ui.checkbox(&mut modifiers.shift, "Shift").changed() {
                    changed = true;
                }
                if ui.checkbox(&mut modifiers.alt, "Alt").changed() {
                    changed = true;
                }
                if ui.checkbox(&mut modifiers.win, "Win").changed() {
                    changed = true;
                }
            });
        }
        Action::KeyPress { key } | Action::KeyRelease { key } => {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text("目标按键").w(76).muted();
                if ui.select(key, VirtualKey::ALL_OPTIONS).w(200).changed() {
                    changed = true;
                }
                ui.text("停止运行时自动释放未抬起键位").text_sm().muted();
            });
        }
        Action::TypeText { text } => {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text("输入内容").w(76).muted();
                if ui
                    .text_input(text)
                    .placeholder("输入要自动键入的文本（支持中英文与符号）")
                    .changed()
                {
                    changed = true;
                }
            });
        }
        Action::Delay { ms, jitter_ms } => {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text("等待时长").w(76).muted();
                if ui.number_input(ms, 0..=3_600_000).step(50).w(130).changed() {
                    changed = true;
                }
                ui.text("ms   随机抖动 ±").text_sm().muted();
                if ui
                    .number_input(jitter_ms, 0..=600_000)
                    .step(10)
                    .w(110)
                    .changed()
                {
                    changed = true;
                }
                ui.text("ms").text_sm().muted();
            });
        }
    }

    changed
}

fn show_coord_target(
    ui: &mut Ui<'_>,
    target: &mut CoordTarget,
    pick_hotkey: HotkeyBinding,
    live_cursor: (i32, i32),
) -> bool {
    let mut changed = false;
    let mut fixed = target.is_fixed();

    ui.row().w_fill().gap(10).items_center().children(|ui| {
        ui.text("定位方式").w(76).muted();
        let seg_changed = ui.segmented(&mut fixed).small().children(|group| {
            group.item(false, "跟随当前鼠标");
            group.item(true, "固定屏幕坐标");
        });
        if seg_changed {
            *target = if fixed {
                CoordTarget::Fixed {
                    x: live_cursor.0,
                    y: live_cursor.1,
                }
            } else {
                CoordTarget::CurrentCursor
            };
            changed = true;
        }
    });

    if let CoordTarget::Fixed { x, y } = target {
        ui.row().w_fill().gap(10).items_center().children(|ui| {
            ui.text("固定坐标").w(76).muted();
            ui.text("X").muted();
            if ui.number_input(x, -16384..=16384).w(105).changed() {
                changed = true;
            }
            ui.text("Y").muted();
            if ui.number_input(y, -16384..=16384).w(105).changed() {
                changed = true;
            }
            ui.kbd(pick_hotkey.display_text());
            ui.text("全局取点").text_sm().muted();
        });
    }

    changed
}

/// 绘制停止条件配置行（无限 / 次数上限 / 时长上限），返回是否变更。
pub fn show_stop_condition(ui: &mut Ui<'_>, stop: &mut StopCondition, count_label: &str) -> bool {
    let mut changed = false;
    let mut kind = stop.kind();

    ui.row().w_fill().gap(10).items_center().children(|ui| {
        ui.text("停止条件").w(76).muted();
        let seg_changed = ui.segmented(&mut kind).small().children(|group| {
            group.item(StopConditionKind::Infinite, "手动停止");
            group.item(StopConditionKind::MaxCount, count_label);
            group.item(StopConditionKind::MaxDurationSecs, "定时停止");
        });
        if seg_changed {
            *stop = match kind {
                StopConditionKind::Infinite => StopCondition::Infinite,
                StopConditionKind::MaxCount => StopCondition::MaxCount(100),
                StopConditionKind::MaxDurationSecs => StopCondition::MaxDurationSecs(60),
            };
            changed = true;
        }

        match stop {
            StopCondition::Infinite => {}
            StopCondition::MaxCount(n) => {
                if ui.number_input(n, 1..=10_000_000).step(10).w(120).changed() {
                    changed = true;
                }
                ui.text("次").text_sm().muted();
            }
            StopCondition::MaxDurationSecs(secs) => {
                if ui.number_input(secs, 1..=86_400).step(10).w(120).changed() {
                    changed = true;
                }
                ui.text("秒").text_sm().muted();
            }
        }
    });

    changed
}
