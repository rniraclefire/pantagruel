use crate::{editor::EditorState, theme::Theme, widgets::tree::TreeRow};
use std::rc::Rc;

fn num<T: egui::emath::Numeric>(ui: &mut egui::Ui, n: &mut T, prefix: &str) -> egui::Response {
    ui.add(
        egui::DragValue::new(n)
            .speed(0.1)
            .max_decimals(3)
            .prefix(prefix),
    )
}

pub fn rows(
    ui: &mut egui::Ui,
    state: &EditorState,
    name_width: f32,
    label: &str,
    value: &mut ree::Value,
) -> bool {
    let row_height = TreeRow::height(ui);

    let row = |depth| TreeRow {
        depth,
        has_children: false,
        expanded: false,
        selected: false,
    };

    let name_cell = |ui: &mut egui::Ui, label: &str| {
        ui.allocate_ui_with_layout(
            egui::vec2(name_width, row_height),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(name_width);
                ui.add(egui::Label::new(label).truncate());
            },
        );
    };

    let mut changed = false;

    match value {
        ree::Value::Bool(v) => {
            row(0).show(ui, |ui| {
                name_cell(ui, label);
                changed = ui.checkbox(v, ()).changed();
            });
        }

        ree::Value::Number(v) => {
            row(0).show(ui, |ui| {
                name_cell(ui, label);
                changed = num(ui, v, "").changed();
            });
        }

        ree::Value::String(v) => {
            row(0).show(ui, |ui| {
                name_cell(ui, label);
                let mut text = v.to_str_lossy().to_string();
                changed = egui::TextEdit::singleline(&mut text)
                    .min_size(egui::vec2(0.0, Theme::of(ui).control_height))
                    .show(ui)
                    .response
                    .changed();
                if changed {
                    *v = text.as_str().into();
                }
            });
        }

        ree::Value::Color3(v) => {
            row(0).show(ui, |ui| {
                name_cell(ui, label);
                let mut rgb = [v.r, v.g, v.b];
                changed = ui.color_edit_button_rgb(&mut rgb).changed();
                if changed {
                    *v = rbx_dom_weak::types::Color3::new(rgb[0], rgb[1], rgb[2]);
                }
            });
        }

        ree::Value::Vector2(v) => {
            row(0).show(ui, |ui| {
                name_cell(ui, label);
                changed = (num(ui, &mut v.x, "X ") | num(ui, &mut v.y, "Y ")).changed();
            });
        }

        ree::Value::Vector3(v) => {
            row(0).show(ui, |ui| {
                name_cell(ui, label);
                changed =
                    (num(ui, &mut v.x, "X ") | num(ui, &mut v.y, "Y ") | num(ui, &mut v.z, "Z "))
                        .changed();
            });
        }

        ree::Value::Rect(v) => {
            row(0).show(ui, |ui| name_cell(ui, label));
            for (part, corner) in [("Min", &mut v.min), ("Max", &mut v.max)] {
                row(1).show(ui, |ui| {
                    name_cell(ui, part);
                    changed |=
                        (num(ui, &mut corner.x, "X ") | num(ui, &mut corner.y, "Y ")).changed();
                });
            }
        }

        ree::Value::EnumItem(v) => {
            let reflection = state.place.reflection();
            let info = reflection.enum_item_info(*v);
            let before = *v;

            row(0).show(ui, |ui| {
                name_cell(ui, label);
                egui::ComboBox::from_id_salt(label)
                    .selected_text(&*info.name)
                    .show_ui(ui, |ui| {
                        for &item in &reflection.enums[info.enum_type as usize].items {
                            ui.selectable_value(v, item, &*reflection.enum_item_info(item).name);
                        }
                    });
            });

            changed = *v != before;
        }

        ree::Value::Dom(v) => match Rc::make_mut(v) {
            rbx_dom_weak::types::Variant::CFrame(cf) => {
                row(0).show(ui, |ui| {
                    name_cell(ui, label);
                    let p = cf.position;
                    ui.weak(format!("{}, {}, {}", p.x, p.y, p.z));
                });
                row(1).show(ui, |ui| {
                    name_cell(ui, "Position");
                    let p = &mut cf.position;
                    changed |= (num(ui, &mut p.x, "X ")
                        | num(ui, &mut p.y, "Y ")
                        | num(ui, &mut p.z, "Z "))
                    .changed();
                });
            }

            rbx_dom_weak::types::Variant::UDim2(v) => {
                row(0).show(ui, |ui| name_cell(ui, label));
                for (part, udim) in [("X", &mut v.x), ("Y", &mut v.y)] {
                    row(1).show(ui, |ui| {
                        name_cell(ui, part);
                        changed |= (num(ui, &mut udim.scale, "Scale ")
                            | num(ui, &mut udim.offset, "Offset "))
                        .changed();
                    });
                }
            }

            rbx_dom_weak::types::Variant::UDim(v) => {
                row(0).show(ui, |ui| {
                    name_cell(ui, label);
                    changed = (num(ui, &mut v.scale, "Scale ") | num(ui, &mut v.offset, "Offset "))
                        .changed();
                });
            }

            rbx_dom_weak::types::Variant::EnumItem(v) => {
                let reflection = state.place.reflection();
                let Some(enum_info) = reflection.enum_by_name(&v.ty) else {
                    row(0).show(ui, |ui| {
                        name_cell(ui, label);
                        ui.weak(format!("{v:?}"));
                    });
                    return changed;
                };

                let before = v.value;
                let current = enum_info
                    .items
                    .iter()
                    .map(|&item| reflection.enum_item_info(item))
                    .find(|info| info.value as u32 == v.value)
                    .map(|info| info.name.to_string())
                    .unwrap_or_else(|| v.value.to_string());

                row(0).show(ui, |ui| {
                    name_cell(ui, label);
                    egui::ComboBox::from_id_salt(label)
                        .selected_text(current)
                        .show_ui(ui, |ui| {
                            for &item in &enum_info.items {
                                let item_info = reflection.enum_item_info(item);
                                ui.selectable_value(
                                    &mut v.value,
                                    item_info.value as u32,
                                    &*item_info.name,
                                );
                            }
                        });
                });

                changed = v.value != before;
            }

            unknown => {
                row(0).show(ui, |ui| {
                    name_cell(ui, label);
                    ui.add(
                        egui::Label::new(egui::RichText::new(format!("{unknown:?}")).weak())
                            .truncate(),
                    );
                });
            }
        },

        unknown => {
            row(0).show(ui, |ui| {
                name_cell(ui, label);
                ui.add(
                    egui::Label::new(egui::RichText::new(format!("{unknown:?}")).weak()).truncate(),
                );
            });
        }
    }

    changed
}
