use cpui::{IconName, Ui};

use crate::model::action::{Action, ActionKind, CoordTarget, MouseActionKind, MouseButton};
use crate::model::key::{HotkeyBinding, VirtualKey};
use crate::model::profile::{StopCondition, StopConditionKind};

/// 表单左侧标签统一宽度，防止窄窗口下中文标签折成竖排。
const LABEL_W: f32 = 72.0;

/// 绘制可复用的动作编辑器，返回配置是否发生变更。
pub fn show_action_editor(
    ui: &mut Ui<'_>,
    action: &mut Action,
    quick_mode: bool,
    pick_hotkey: HotkeyBinding,
    live_cursor: (i32, i32),
    capturing_key: &mut bool,
) -> bool {
    let mut changed = false;

    let mut kind = action.kind();
    let kind_options = if quick_mode {
        ActionKind::QUICK_OPTIONS
    } else {
        ActionKind::ALL_OPTIONS
    };

    ui.row().w_fill().gap(10).items_center().children(|ui| {
        ui.text("动作类型").w(LABEL_W).truncate().muted();
        if ui.select(&mut kind, kind_options).small().w(200).changed() {
            *action = Action::default_for_kind(kind);
            *capturing_key = false;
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
                ui.text("鼠标按键").w(LABEL_W).truncate().muted();
                if ui
                    .select(button, MouseButton::OPTIONS)
                    .small()
                    .w(120)
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .select(kind, MouseActionKind::OPTIONS)
                    .small()
                    .w(120)
                    .changed()
                {
                    changed = true;
                }
            });
            changed |= show_coord_target(ui, target, pick_hotkey, live_cursor);
        }
        Action::MouseMove { x, y } => {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.text("目标坐标").w(LABEL_W).truncate().muted();
                ui.text("X").truncate().muted();
                if ui
                    .number_input(x, -16384..=16384)
                    .small()
                    .no_steppers()
                    .w(78)
                    .changed()
                {
                    changed = true;
                }
                ui.text("Y").truncate().muted();
                if ui
                    .number_input(y, -16384..=16384)
                    .small()
                    .no_steppers()
                    .w(78)
                    .changed()
                {
                    changed = true;
                }
                ui.kbd(pick_hotkey.display_text());
                ui.text("全局取点").text_sm().truncate().muted();
            });
        }
        Action::MouseWheel { delta, target } => {
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                ui.text("滚动格数").w(LABEL_W).truncate().muted();
                if ui.number_input(delta, -50..=50).small().w(68).changed() {
                    changed = true;
                }
                ui.text("正值向上，负值向下").text_sm().truncate().muted();
            });
            changed |= show_coord_target(ui, target, pick_hotkey, live_cursor);
        }
        Action::KeyTap { key, modifiers } => {
            modifiers.sanitize_for_key(*key);
            let is_ctrl_key = matches!(key, VirtualKey::LCtrl | VirtualKey::RCtrl);
            let is_shift_key = matches!(key, VirtualKey::LShift | VirtualKey::RShift);
            let is_alt_key = matches!(key, VirtualKey::LAlt | VirtualKey::RAlt);
            let is_win_key = matches!(key, VirtualKey::LWin);

            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.text("目标按键").w(LABEL_W).truncate().muted();
                if ui
                    .select(key, VirtualKey::ALL_OPTIONS)
                    .small()
                    .w(165)
                    .disabled(*capturing_key)
                    .changed()
                {
                    modifiers.sanitize_for_key(*key);
                    changed = true;
                }
                show_key_capture_button(
                    ui,
                    capturing_key,
                    "点击后直接按下键盘按键即可录入（支持单键与组合键）",
                );
            });
            if *capturing_key {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.text("").w(LABEL_W);
                    ui.badge("等待按键输入").primary();
                    ui.text("请直接按下目标键或组合键（如 Space、Ctrl+C）")
                        .text_sm()
                        .truncate()
                        .muted();
                });
            }
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("组合修饰").w(LABEL_W).truncate().muted();
                if ui
                    .checkbox(&mut modifiers.ctrl, "Ctrl")
                    .disabled(*capturing_key || is_ctrl_key)
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .checkbox(&mut modifiers.shift, "Shift")
                    .disabled(*capturing_key || is_shift_key)
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .checkbox(&mut modifiers.alt, "Alt")
                    .disabled(*capturing_key || is_alt_key)
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .checkbox(&mut modifiers.win, "Win")
                    .disabled(*capturing_key || is_win_key)
                    .changed()
                {
                    changed = true;
                }
            });
        }
        Action::KeyPress { key } | Action::KeyRelease { key } => {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.text("目标按键").w(LABEL_W).truncate().muted();
                if ui
                    .select(key, VirtualKey::ALL_OPTIONS)
                    .small()
                    .w(165)
                    .disabled(*capturing_key)
                    .changed()
                {
                    changed = true;
                }
                show_key_capture_button(
                    ui,
                    capturing_key,
                    "点击后直接按下键盘上的任意单个按键即可录入",
                );
            });
            if *capturing_key {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    ui.text("").w(LABEL_W);
                    ui.badge("等待按键输入").primary();
                    ui.text("请按下任意单键（支持 Shift / Ctrl / Alt / 小键盘）")
                        .text_sm()
                        .truncate()
                        .muted();
                });
            } else {
                ui.row().w_fill().gap(10).items_center().children(|ui| {
                    ui.text("").w(LABEL_W);
                    ui.text("停止运行时将自动释放所有尚未抬起的键位")
                        .text_sm()
                        .muted();
                });
            }
        }
        Action::TypeText { text } => {
            ui.row()
                .w_fill()
                .min_w(0)
                .gap(10)
                .items_center()
                .children(|ui| {
                    ui.text("输入内容").w(LABEL_W).truncate().muted();
                    if ui
                        .text_input(text)
                        .small()
                        .placeholder("输入要自动键入的文本（支持中英文与符号）")
                        .changed()
                    {
                        changed = true;
                    }
                });
        }
        Action::Delay { ms, jitter_ms } => {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.text("等待时长").w(LABEL_W).truncate().muted();
                if ui
                    .number_input(ms, 0..=3_600_000)
                    .step(50)
                    .small()
                    .w(76)
                    .changed()
                {
                    changed = true;
                }
                ui.text("ms").text_sm().truncate().muted();
            });
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.text("随机抖动").w(LABEL_W).truncate().muted();
                ui.text("±").text_sm().truncate().muted();
                if ui
                    .number_input(jitter_ms, 0..=600_000)
                    .step(10)
                    .small()
                    .w(76)
                    .changed()
                {
                    changed = true;
                }
                ui.text("ms").text_sm().truncate().muted();
            });
        }
    }

    changed
}

fn show_key_capture_button(ui: &mut Ui<'_>, capturing: &mut bool, idle_tooltip: &str) {
    let label = if *capturing {
        "请按键… (取消)"
    } else {
        "键盘录入"
    };
    let btn = ui.button(label).icon(IconName::Keyboard).small();
    let clicked = if *capturing {
        btn.primary()
            .tooltip("请直接按下目标按键；再次点击取消录入")
            .clicked()
    } else {
        btn.outline().tooltip(idle_tooltip).clicked()
    };
    if clicked {
        *capturing = !*capturing;
    }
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
        ui.text("定位方式").w(LABEL_W).truncate().muted();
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
        ui.row().w_fill().gap(8).items_center().children(|ui| {
            ui.text("固定坐标").w(LABEL_W).truncate().muted();
            ui.text("X").truncate().muted();
            if ui
                .number_input(x, -16384..=16384)
                .small()
                .no_steppers()
                .w(68)
                .changed()
            {
                changed = true;
            }
            ui.text("Y").truncate().muted();
            if ui
                .number_input(y, -16384..=16384)
                .small()
                .no_steppers()
                .w(68)
                .changed()
            {
                changed = true;
            }
            ui.kbd(pick_hotkey.display_text());
            ui.text("全局取点").text_sm().truncate().muted();
        });
    }

    changed
}

/// 绘制停止条件配置（分段选择 + 按模式区分文案的上限数值行），杜绝窄面板横向溢出。
pub fn show_stop_condition(
    ui: &mut Ui<'_>,
    stop: &mut StopCondition,
    count_label: &str,
    unit_label: &str,
) -> bool {
    let mut changed = false;
    let mut kind = stop.kind();

    ui.row().w_fill().gap(10).items_center().children(|ui| {
        ui.text("停止条件").w(LABEL_W).truncate().muted();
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
    });

    match stop {
        StopCondition::Infinite => {}
        StopCondition::MaxCount(n) => {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.text("执行上限").w(LABEL_W).truncate().muted();
                if ui
                    .number_input(n, 1..=10_000_000)
                    .step(10)
                    .small()
                    .w(84)
                    .changed()
                {
                    changed = true;
                }
                ui.text(format!("{unit_label}后自动停止"))
                    .text_sm()
                    .truncate()
                    .muted();
            });
        }
        StopCondition::MaxDurationSecs(secs) => {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                ui.text("运行限时").w(LABEL_W).truncate().muted();
                if ui
                    .number_input(secs, 1..=86_400)
                    .step(10)
                    .small()
                    .w(84)
                    .changed()
                {
                    changed = true;
                }
                ui.text("秒后自动停止").text_sm().truncate().muted();
            });
        }
    }

    changed
}

/// 生成停止条件的简短摘要文本，用于折叠面板标题栏胶囊展示。
pub fn stop_condition_summary(stop: StopCondition, unit: &str) -> String {
    match stop {
        StopCondition::Infinite => "手动停止".to_owned(),
        StopCondition::MaxCount(n) => format!("限 {n} {unit}"),
        StopCondition::MaxDurationSecs(s) => format!("限时 {s}s"),
    }
}
