use cpui::Ui;

use crate::model::action::Action;
use crate::model::key::HotkeyBinding;
use crate::model::profile::{MacroStep, Profile};
use crate::ui::action_editor::{show_action_editor, show_stop_condition};

/// 宏序列编排主面板（左列表 + 右编辑器），返回配置是否修改。
pub fn show_macro_panel(
    ui: &mut Ui<'_>,
    profile: &mut Profile,
    selected_idx: &mut usize,
    running_step: Option<usize>,
    pick_hotkey: HotkeyBinding,
    live_cursor: (i32, i32),
) -> bool {
    let mut changed = false;

    if !profile.macro_steps.is_empty() && *selected_idx >= profile.macro_steps.len() {
        *selected_idx = profile.macro_steps.len() - 1;
    }

    ui.row().fill().p(14).gap(12).children(|ui| {
        // 左侧：步骤列表 + 循环控制
        ui.column()
            .w(340)
            .h_fill()
            .p(12)
            .gap(10)
            .bg_surface()
            .bordered()
            .rounded_lg()
            .children(|ui| {
                ui.row().w_fill().items_center().gap(6).children(|ui| {
                    ui.heading("宏步骤列表");
                    ui.badge(format!("{}", profile.macro_steps.len()));
                    ui.spacer();
                    if ui.button("+ 新增").primary().small().clicked() {
                        let next_id = profile.next_step_id();
                        profile
                            .macro_steps
                            .push(MacroStep::new(next_id, Action::default_quick()));
                        *selected_idx = profile.macro_steps.len() - 1;
                        changed = true;
                    }
                });
                ui.separator();

                if profile.macro_steps.is_empty() {
                    ui.empty("暂无宏步骤")
                        .description("点击右上角“+ 新增”添加鼠标、键盘或延时动作。");
                } else {
                    let mut move_up: Option<usize> = None;
                    let mut move_down: Option<usize> = None;
                    let mut duplicate_idx: Option<usize> = None;
                    let mut remove_idx: Option<usize> = None;
                    let len = profile.macro_steps.len();

                    ui.scroll().fill().children(|ui| {
                        ui.column().w_fill().gap(6).children(|ui| {
                            let theme = ui.theme();
                            for (idx, step) in profile.macro_steps.iter_mut().enumerate() {
                                let is_selected = *selected_idx == idx;
                                let is_running = running_step == Some(idx);

                                ui.key(step.id, |ui| {
                                    let row_bg = if is_running {
                                        theme.success.alpha(0.14)
                                    } else if is_selected {
                                        theme.accent.alpha(0.12)
                                    } else {
                                        theme.muted.alpha(0.55)
                                    };
                                    let border_color = if is_running {
                                        theme.success
                                    } else if is_selected {
                                        theme.accent
                                    } else {
                                        theme.border
                                    };

                                    let (_, resp) = ui
                                        .column()
                                        .w_fill()
                                        .px(10)
                                        .py(8)
                                        .gap(6)
                                        .bg(row_bg)
                                        .border(1, border_color)
                                        .rounded_md()
                                        .children_with_response(|ui| {
                                            ui.row().w_fill().gap(6).items_center().children(
                                                |ui| {
                                                    if ui.checkbox(&mut step.enabled, "").changed()
                                                    {
                                                        changed = true;
                                                    }
                                                    let title = step.display_title(idx);
                                                    {
                                                        let txt =
                                                            ui.text(title).truncate().w_fill();
                                                        if !step.enabled {
                                                            txt.muted();
                                                        } else if is_selected {
                                                            txt.font_bold();
                                                        }
                                                    }
                                                    if is_running {
                                                        ui.badge("执行中").success();
                                                    }
                                                },
                                            );

                                            ui.row().w_fill().gap(4).items_center().children(
                                                |ui| {
                                                    let delay_info = if step.jitter_after_ms > 0 {
                                                        format!(
                                                            "后置 {}±{}ms",
                                                            step.delay_after_ms,
                                                            step.jitter_after_ms
                                                        )
                                                    } else {
                                                        format!("后置 {}ms", step.delay_after_ms)
                                                    };
                                                    ui.text(delay_info).text_sm().muted();
                                                    ui.spacer();
                                                    if ui
                                                        .button("↑")
                                                        .ghost()
                                                        .small()
                                                        .disabled(idx == 0)
                                                        .tooltip("上移")
                                                        .clicked()
                                                    {
                                                        move_up = Some(idx);
                                                    }
                                                    if ui
                                                        .button("↓")
                                                        .ghost()
                                                        .small()
                                                        .disabled(idx + 1 >= len)
                                                        .tooltip("下移")
                                                        .clicked()
                                                    {
                                                        move_down = Some(idx);
                                                    }
                                                    if ui.button("复制").ghost().small().clicked()
                                                    {
                                                        duplicate_idx = Some(idx);
                                                    }
                                                    if ui.button("删").ghost().small().clicked() {
                                                        remove_idx = Some(idx);
                                                    }
                                                },
                                            );
                                        });
                                    if resp.clicked() {
                                        *selected_idx = idx;
                                    }
                                });
                            }
                        });
                    });

                    if let Some(i) = move_up
                        && i > 0
                    {
                        profile.macro_steps.swap(i, i - 1);
                        if *selected_idx == i {
                            *selected_idx = i - 1;
                        }
                        changed = true;
                    } else if let Some(i) = move_down
                        && i + 1 < profile.macro_steps.len()
                    {
                        profile.macro_steps.swap(i, i + 1);
                        if *selected_idx == i {
                            *selected_idx = i + 1;
                        }
                        changed = true;
                    } else if let Some(i) = duplicate_idx {
                        let next_id = profile.next_step_id();
                        let mut copy = profile.macro_steps[i].clone();
                        copy.id = next_id;
                        profile.macro_steps.insert(i + 1, copy);
                        *selected_idx = i + 1;
                        changed = true;
                    } else if let Some(i) = remove_idx {
                        profile.macro_steps.remove(i);
                        if *selected_idx >= profile.macro_steps.len()
                            && !profile.macro_steps.is_empty()
                        {
                            *selected_idx = profile.macro_steps.len() - 1;
                        }
                        changed = true;
                    }
                }
            });

        // 右侧：当前步骤属性编辑 + 轮次循环设置
        ui.column().fill().gap(12).children(|ui| {
            ui.scroll().fill().children(|ui| {
                ui.column().w_fill().gap(12).children(|ui| {
                    // 选中步骤编辑器
                    ui.column()
                        .w_fill()
                        .p(16)
                        .gap(12)
                        .bg_surface()
                        .bordered()
                        .rounded_lg()
                        .children(|ui| {
                            if let Some(step) = profile.macro_steps.get_mut(*selected_idx) {
                                ui.row().w_fill().items_center().children(|ui| {
                                    ui.heading(format!("编辑步骤 #{}", *selected_idx + 1));
                                    ui.spacer();
                                    if ui.switch(&mut step.enabled, "启用此步骤").changed() {
                                        changed = true;
                                    }
                                });
                                ui.separator();

                                ui.row().w_fill().gap(10).items_center().children(|ui| {
                                    ui.text("步骤备注").w(76).muted();
                                    if ui
                                        .text_input(&mut step.label)
                                        .placeholder("可选名称，如：点击确认按钮")
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });

                                changed |= show_action_editor(
                                    ui,
                                    &mut step.action,
                                    false,
                                    pick_hotkey,
                                    live_cursor,
                                );

                                ui.separator();

                                ui.row().w_fill().gap(10).items_center().children(|ui| {
                                    ui.text("单步重复").w(76).muted();
                                    if ui.number_input(&mut step.repeat, 1..=9999).w(96).changed() {
                                        changed = true;
                                    }
                                    ui.text("次").text_sm().muted();

                                    ui.text("后置延时").ml(8).muted();
                                    if ui
                                        .number_input(&mut step.delay_after_ms, 0..=3_600_000)
                                        .step(50)
                                        .w(108)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.text("±").text_sm().muted();
                                    if ui
                                        .number_input(&mut step.jitter_after_ms, 0..=600_000)
                                        .step(10)
                                        .w(92)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.text("ms").text_sm().muted();
                                });
                            } else {
                                ui.empty("未选中步骤")
                                    .description("请在左侧新增或选择一个宏步骤进行编辑。");
                            }
                        });

                    // 宏轮次与停止条件设置
                    ui.column()
                        .w_fill()
                        .p(16)
                        .gap(12)
                        .bg_surface()
                        .bordered()
                        .rounded_lg()
                        .children(|ui| {
                            ui.heading("宏循环与停止条件");
                            ui.separator();

                            ui.row().w_fill().gap(10).items_center().children(|ui| {
                                ui.text("轮次间隔").w(76).muted();
                                if ui
                                    .number_input(&mut profile.macro_loop_delay_ms, 0..=3_600_000)
                                    .step(100)
                                    .w(120)
                                    .changed()
                                {
                                    changed = true;
                                }
                                ui.text("ms   随机抖动 ±").text_sm().muted();
                                if ui
                                    .number_input(&mut profile.macro_loop_jitter_ms, 0..=600_000)
                                    .step(20)
                                    .w(105)
                                    .changed()
                                {
                                    changed = true;
                                }
                                ui.text("ms").text_sm().muted();
                            });

                            changed |=
                                show_stop_condition(ui, &mut profile.stop_condition, "指定轮次");
                        });
                });
            });
        });
    });

    changed
}
