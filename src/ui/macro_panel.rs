use cpui::{IconName, Scrollbar, Ui};

use crate::model::action::Action;
use crate::model::key::HotkeyBinding;
use crate::model::profile::{MacroStep, Profile};
use crate::ui::action_editor::{show_action_editor, show_stop_condition, stop_condition_summary};

const LABEL_W: f32 = 72.0;

/// 宏序列编排主面板（左可拖拽步骤列表 + 右独立滚动编辑区与可折叠循环卡片），返回配置是否修改。
#[allow(clippy::too_many_arguments)]
pub fn show_macro_panel(
    ui: &mut Ui<'_>,
    profile: &mut Profile,
    selected_idx: &mut usize,
    loop_card_expanded: &mut bool,
    running_step: Option<usize>,
    pick_hotkey: HotkeyBinding,
    live_cursor: (i32, i32),
    capturing_key: &mut bool,
) -> bool {
    let mut changed = false;

    if !profile.macro_steps.is_empty() && *selected_idx >= profile.macro_steps.len() {
        *selected_idx = profile.macro_steps.len() - 1;
    }

    ui.row().fill().p(16).gap(14).children(|ui| {
        // 左侧：可拖拽排序的步骤列表
        ui.column()
            .w(300)
            .h_fill()
            .p(12)
            .gap(10)
            .bg_surface()
            .bordered()
            .rounded_lg()
            .children(|ui| {
                ui.row().w_fill().items_center().gap(6).children(|ui| {
                    ui.heading("宏步骤");
                    ui.badge(format!("{}", profile.macro_steps.len()));
                    ui.spacer();
                    // 降级为描边次级按钮，避免与底部“开始运行”抢夺主视觉焦点
                    if ui
                        .button("新增")
                        .icon(IconName::Plus)
                        .outline()
                        .small()
                        .clicked()
                    {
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
                    let mut add_first = false;
                    ui.empty("暂无宏步骤")
                        .icon(IconName::Checklist)
                        .description("添加鼠标、键盘或延时动作以编排流程")
                        .children(|ui| {
                            if ui
                                .button("新增步骤")
                                .icon(IconName::Plus)
                                .outline()
                                .small()
                                .clicked()
                            {
                                add_first = true;
                            }
                        });
                    if add_first {
                        let next_id = profile.next_step_id();
                        profile
                            .macro_steps
                            .push(MacroStep::new(next_id, Action::default_quick()));
                        *selected_idx = 0;
                        changed = true;
                    }
                } else {
                    let step_ids: Vec<u64> = profile.macro_steps.iter().map(|s| s.id).collect();
                    let selected_id = step_ids.get(*selected_idx).copied();
                    let running_id = running_step.and_then(|i| step_ids.get(i).copied());

                    let mut clicked_id: Option<u64> = None;
                    let mut duplicate_id: Option<u64> = None;
                    let mut remove_id: Option<u64> = None;

                    ui.scroll()
                        .fill()
                        .scrollbar(Scrollbar::Auto)
                        .children(|ui| {
                            ui.column().w_fill().pr(6).children(|ui| {
                                let moved = ui
                                    .reorderable(&mut profile.macro_steps, |step| step.id)
                                    .w_fill()
                                    .gap(6)
                                    .show(|ui, step, item| {
                                        let idx = step_ids
                                            .iter()
                                            .position(|&id| id == step.id)
                                            .unwrap_or(0);
                                        let is_selected = selected_id == Some(step.id);
                                        let is_running = running_id == Some(step.id);
                                        let theme = ui.theme();

                                        let row_bg = if is_running {
                                            theme.success.alpha(0.16)
                                        } else if is_selected {
                                            theme.accent.alpha(0.16)
                                        } else {
                                            theme.muted.alpha(0.75)
                                        };
                                        let border_color = if is_running {
                                            theme.success
                                        } else if is_selected {
                                            theme.accent
                                        } else {
                                            theme.border
                                        };

                                        ui.column()
                                            .w_fill()
                                            .px(8)
                                            .py(7)
                                            .gap(4)
                                            .bg(row_bg)
                                            .border(1, border_color)
                                            .rounded_md()
                                            .children(|ui| {
                                                // 第一行：拖拽手柄 + 启用勾选 + 标题 + 运行中标记
                                                ui.row().w_fill().gap(6).items_center().children(
                                                    |ui| {
                                                        ui.icon(IconName::GripVertical)
                                                            .size(14)
                                                            .text_color(theme.muted_foreground)
                                                            .tooltip("拖拽调整执行顺序");
                                                        if ui
                                                            .checkbox(&mut step.enabled, "")
                                                            .changed()
                                                        {
                                                            changed = true;
                                                        }
                                                        let title = step.card_title(idx);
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
                                                            ui.badge("运行中").success();
                                                        }
                                                    },
                                                );

                                                // 第二行：合并动作摘要与后置延时 + 复制/删除图标按钮
                                                ui.row().w_fill().gap(4).items_center().children(
                                                    |ui| {
                                                        ui.text(step.card_subtitle())
                                                            .text_sm()
                                                            .truncate()
                                                            .w_fill()
                                                            .muted();
                                                        if ui
                                                            .button("复制步骤")
                                                            .icon(IconName::Copy)
                                                            .icon_only()
                                                            .ghost()
                                                            .small()
                                                            .tooltip("复制此步骤")
                                                            .clicked()
                                                        {
                                                            duplicate_id = Some(step.id);
                                                        }
                                                        if ui
                                                            .button("删除步骤")
                                                            .icon(IconName::Trash)
                                                            .icon_only()
                                                            .ghost()
                                                            .small()
                                                            .tooltip("删除此步骤")
                                                            .clicked()
                                                        {
                                                            remove_id = Some(step.id);
                                                        }
                                                    },
                                                );
                                            });

                                        if item.clicked() {
                                            clicked_id = Some(step.id);
                                        }
                                    });

                                if let Some((from, to)) = moved {
                                    if *selected_idx == from {
                                        *selected_idx = to;
                                    } else if from < *selected_idx && *selected_idx <= to {
                                        *selected_idx -= 1;
                                    } else if to <= *selected_idx && *selected_idx < from {
                                        *selected_idx += 1;
                                    }
                                    changed = true;
                                }
                            });
                        });

                    if let Some(id) = clicked_id
                        && let Some(pos) = profile.macro_steps.iter().position(|s| s.id == id)
                    {
                        if *selected_idx != pos {
                            *capturing_key = false;
                        }
                        *selected_idx = pos;
                    }
                    if let Some(id) = duplicate_id
                        && let Some(pos) = profile.macro_steps.iter().position(|s| s.id == id)
                    {
                        let next_id = profile.next_step_id();
                        let mut copy = profile.macro_steps[pos].clone();
                        copy.id = next_id;
                        profile.macro_steps.insert(pos + 1, copy);
                        *selected_idx = pos + 1;
                        changed = true;
                    } else if let Some(id) = remove_id
                        && let Some(pos) = profile.macro_steps.iter().position(|s| s.id == id)
                    {
                        profile.macro_steps.remove(pos);
                        if *selected_idx >= profile.macro_steps.len()
                            && !profile.macro_steps.is_empty()
                        {
                            *selected_idx = profile.macro_steps.len() - 1;
                        }
                        changed = true;
                    }

                    ui.text("拖拽可调顺序 · Alt+↑/↓ 键盘排序")
                        .text_sm()
                        .truncate()
                        .muted();
                }
            });

        // 右侧：独立垂直滚动区（右边界与顶栏/底栏 16px 对齐，内容超长时自动显示滚动条）
        ui.scroll()
            .fill()
            .scrollbar(Scrollbar::Auto)
            .children(|ui| {
                ui.column().w_fill().min_w(0).pb(16).gap(12).children(|ui| {
                    // 卡片 1：当前选中步骤编辑器
                    ui.column()
                        .w_fill()
                        .min_w(0)
                        .p(14)
                        .gap(10)
                        .bg_surface()
                        .bordered()
                        .rounded_lg()
                        .children(|ui| {
                            if let Some(step) = profile.macro_steps.get_mut(*selected_idx) {
                                ui.row().w_fill().items_center().gap(8).children(|ui| {
                                    ui.heading(format!("编辑步骤 #{}", *selected_idx + 1));
                                    ui.spacer();
                                    if ui.switch(&mut step.enabled, "启用").changed() {
                                        changed = true;
                                    }
                                });
                                ui.separator();

                                ui.row()
                                    .w_fill()
                                    .min_w(0)
                                    .gap(10)
                                    .items_center()
                                    .children(|ui| {
                                        ui.text("步骤备注").w(LABEL_W).truncate().muted();
                                        if ui
                                            .text_input(&mut step.label)
                                            .small()
                                            .placeholder("可选备注，如：点击确认按钮")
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
                                    capturing_key,
                                );

                                ui.separator();

                                // 独立行 1：单步重复
                                ui.row().w_fill().gap(8).items_center().children(|ui| {
                                    ui.text("单步重复").w(LABEL_W).truncate().muted();
                                    if ui
                                        .number_input(&mut step.repeat, 1..=9999)
                                        .small()
                                        .w(72)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.text("次").text_sm().truncate().muted();
                                });

                                // 独立行 2：后置延时与随机抖动（各自紧凑，不再挤压折行）
                                ui.row().w_fill().gap(8).items_center().children(|ui| {
                                    ui.text("后置延时").w(LABEL_W).truncate().muted();
                                    if ui
                                        .number_input(&mut step.delay_after_ms, 0..=3_600_000)
                                        .step(50)
                                        .small()
                                        .w(72)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.text("ms").text_sm().truncate().muted();
                                    ui.text("±").ml(6).text_sm().truncate().muted();
                                    if ui
                                        .number_input(&mut step.jitter_after_ms, 0..=600_000)
                                        .step(10)
                                        .small()
                                        .w(64)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.text("ms").text_sm().truncate().muted();
                                });
                            } else {
                                let (title, desc) = if profile.macro_steps.is_empty() {
                                    ("尚未创建步骤", "点击左侧「新增步骤」添加第一个动作")
                                } else {
                                    ("未选中步骤", "请在左侧点击任意步骤以编辑其参数")
                                };
                                ui.empty(title).icon(IconName::Edit).description(desc);
                            }
                        });

                    // 卡片 2：宏循环与停止条件（可折叠卡片，折叠态用胶囊展示摘要）
                    let loop_summary = {
                        let delay_part = if profile.macro_loop_jitter_ms > 0 {
                            format!(
                                "间隔 {}±{}ms",
                                profile.macro_loop_delay_ms, profile.macro_loop_jitter_ms
                            )
                        } else {
                            format!("间隔 {}ms", profile.macro_loop_delay_ms)
                        };
                        format!(
                            "{delay_part} · {}",
                            stop_condition_summary(profile.stop_condition, "轮")
                        )
                    };

                    ui.column()
                        .w_fill()
                        .min_w(0)
                        .p(14)
                        .gap(10)
                        .bg_surface()
                        .bordered()
                        .rounded_lg()
                        .children(|ui| {
                            let chevron = if *loop_card_expanded {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            };
                            let (_, header_resp) = ui
                                .row()
                                .w_fill()
                                .gap(8)
                                .items_center()
                                .children_with_response(|ui| {
                                    ui.icon(chevron).size(16);
                                    ui.heading("宏循环与停止条件");
                                    ui.spacer();
                                    ui.badge(loop_summary);
                                });
                            if header_resp.clicked() {
                                *loop_card_expanded = !*loop_card_expanded;
                            }

                            if *loop_card_expanded {
                                ui.separator();

                                ui.row().w_fill().gap(8).items_center().children(|ui| {
                                    ui.text("轮次间隔").w(LABEL_W).truncate().muted();
                                    if ui
                                        .number_input(
                                            &mut profile.macro_loop_delay_ms,
                                            0..=3_600_000,
                                        )
                                        .step(100)
                                        .small()
                                        .w(72)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.text("ms").text_sm().truncate().muted();
                                    ui.text("±").ml(6).text_sm().truncate().muted();
                                    if ui
                                        .number_input(
                                            &mut profile.macro_loop_jitter_ms,
                                            0..=600_000,
                                        )
                                        .step(20)
                                        .small()
                                        .w(64)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.text("ms").text_sm().truncate().muted();
                                });

                                changed |= show_stop_condition(
                                    ui,
                                    &mut profile.stop_condition,
                                    "指定轮次",
                                    "轮",
                                );
                            }
                        });
                });
            });
    });

    changed
}
