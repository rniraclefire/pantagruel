use crate::{
    editor::{DraggedInstances, Session},
    math,
    widgets::{text_field::text_field, tree::TreeRow},
};
use rbx_dom_weak::types::Variant;
use std::{fmt::Debug, rc::Rc};

pub fn edit(
    ui: &mut egui::Ui,
    session: &Session,
    name_width: f32,
    label: &str,
    value: &mut ree::Value,
) -> bool {
    let layout = RowLayout { name_width };

    match value {
        ree::Value::Bool(v) => layout.field(ui, 0, label, |ui| ui.checkbox(v, ()).changed()),

        ree::Value::Number(v) => layout.field(ui, 0, label, |ui| num(ui, v, "").changed()),

        ree::Value::String(v) => layout.field(ui, 0, label, |ui| {
            let mut text = v.to_str_lossy().to_string();
            let changed = ui.add(text_field(ui, &mut text)).changed();
            if changed {
                *v = text.as_str().into();
            }
            changed
        }),

        ree::Value::Color3(v) => layout.field(ui, 0, label, |ui| {
            let mut rgb = [v.r, v.g, v.b];
            let changed = ui.color_edit_button_rgb(&mut rgb).changed();
            if changed {
                *v = rbx_dom_weak::types::Color3::new(rgb[0], rgb[1], rgb[2]);
            }
            changed
        }),

        ree::Value::Vector2(v) => layout.field(ui, 0, label, |ui| xy(ui, &mut v.x, &mut v.y)),

        ree::Value::Vector3(v) => {
            layout.field(ui, 0, label, |ui| xyz(ui, &mut v.x, &mut v.y, &mut v.z))
        }

        ree::Value::Rect(v) => {
            layout.header(ui, label);
            let mut changed = false;
            for (part, corner) in [("Min", &mut v.min), ("Max", &mut v.max)] {
                changed |= layout.field(ui, 1, part, |ui| xy(ui, &mut corner.x, &mut corner.y));
            }
            changed
        }

        ree::Value::EnumItem(v) => {
            let reflection = session.place.reflection();
            let info = reflection.enum_item_info(*v);
            let items = reflection.enums[info.enum_type as usize]
                .items
                .iter()
                .map(|&item| (item, reflection.enum_item_info(item).name.to_string()));
            layout.field(ui, 0, label, |ui| {
                enum_combo(ui, label, &*info.name, items, v)
            })
        }

        ree::Value::Dom(v) => match Rc::make_mut(v) {
            Variant::CFrame(cf) => {
                layout.header(ui, label);
                let p = &mut cf.position;
                let moved = layout.field(ui, 1, "Position", |ui| {
                    xyz(ui, &mut p.x, &mut p.y, &mut p.z)
                });

                let mut degrees = math::orientation_degrees(*cf);
                let rotated = layout.field(ui, 1, "Orientation", |ui| {
                    let [x, y, z] = &mut degrees;
                    xyz(ui, x, y, z)
                });
                if rotated {
                    *cf = math::with_orientation_degrees(*cf, degrees);
                }
                moved || rotated
            }

            Variant::UDim2(v) => {
                layout.header(ui, label);
                let mut changed = false;
                for (part, udim) in [("X", &mut v.x), ("Y", &mut v.y)] {
                    changed |= layout.field(ui, 1, part, |ui| {
                        udim_edit(ui, &mut udim.scale, &mut udim.offset)
                    });
                }
                changed
            }

            Variant::UDim(v) => layout.field(ui, 0, label, |ui| {
                udim_edit(ui, &mut v.scale, &mut v.offset)
            }),

            Variant::EnumItem(v) => {
                let reflection = session.place.reflection();
                let Some(enum_info) = reflection.enum_by_name(&v.ty) else {
                    return layout.fallback(ui, label, v);
                };

                let current = enum_info
                    .items
                    .iter()
                    .map(|&item| reflection.enum_item_info(item))
                    .find(|info| info.value as u32 == v.value)
                    .map(|info| info.name.to_string())
                    .unwrap_or_else(|| v.value.to_string());

                let items = enum_info.items.iter().map(|&item| {
                    let info = reflection.enum_item_info(item);
                    (info.value as u32, info.name.to_string())
                });
                layout.field(ui, 0, label, |ui| {
                    enum_combo(ui, label, current, items, &mut v.value)
                })
            }

            unknown => layout.fallback(ui, label, unknown),
        },

        unknown => layout.fallback(ui, label, unknown),
    }
}

pub enum RefEdit {
    Unchanged,
    Set(Option<ree::InstanceId>),
    Pick,
}

pub fn instance_ref(
    ui: &mut egui::Ui,
    session: &Session,
    name_width: f32,
    label: &str,
    value: &ree::Value,
) -> RefEdit {
    let place = &session.place;
    let current = match value {
        ree::Value::Instance(id) if place.exists(*id) => Some(*id),
        _ => None,
    };

    let mut edit = RefEdit::Unchanged;
    RowLayout { name_width }.field(ui, 0, label, |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if current.is_some() && ui.small_button("×").on_hover_text("Clear").clicked() {
                edit = RefEdit::Set(None);
            }

            let text = match current {
                Some(id) => egui::RichText::new(place.name(id)),
                None => egui::RichText::new("None").weak(),
            };
            let button = egui::Button::new(text)
                .truncate()
                .min_size(egui::vec2(ui.available_width(), 0.0));
            let response = ui.add(button);
            let response = match current {
                Some(id) => response.on_hover_text(place.full_name(id)),
                None => response.on_hover_text("Click, then pick an instance in the Explorer"),
            };

            if response.clicked() {
                edit = RefEdit::Pick;
            }
            if let Some(dragged) = response.dnd_hover_payload::<DraggedInstances>()
                && dragged.0.len() == 1
            {
                ui.painter().rect_stroke(
                    response.rect,
                    ui.visuals().widgets.active.corner_radius,
                    ui.visuals().selection.stroke,
                    egui::StrokeKind::Inside,
                );
            }
            if let Some(dragged) = response.dnd_release_payload::<DraggedInstances>()
                && let [id] = dragged.0.as_slice()
            {
                edit = RefEdit::Set(Some(*id));
            }
        });
        false
    });
    edit
}

struct RowLayout {
    name_width: f32,
}

impl RowLayout {
    fn field(
        &self,
        ui: &mut egui::Ui,
        depth: usize,
        label: &str,
        body: impl FnOnce(&mut egui::Ui) -> bool,
    ) -> bool {
        let mut changed = false;
        TreeRow {
            depth,
            has_children: false,
            expanded: false,
            selected: false,
            draggable: false,
        }
        .show(ui, |ui| {
            self.name_cell(ui, label, depth);
            changed = body(ui);
        });
        changed
    }

    fn header(&self, ui: &mut egui::Ui, label: &str) {
        self.field(ui, 0, label, |_| false);
    }

    fn fallback(&self, ui: &mut egui::Ui, label: &str, value: &dyn Debug) -> bool {
        self.field(ui, 0, label, |ui| {
            let text = egui::RichText::new(format!("{value:?}")).weak();
            ui.add(egui::Label::new(text).truncate());
            false
        })
    }

    fn name_cell(&self, ui: &mut egui::Ui, label: &str, depth: usize) {
        let height = TreeRow::height(ui);
        let width = (self.name_width - depth as f32 * ui.spacing().indent).max(0.0);
        ui.allocate_ui_with_layout(
            egui::vec2(width, height),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(width);
                ui.add(egui::Label::new(label).truncate());
            },
        );
    }
}

fn num<T: egui::emath::Numeric>(ui: &mut egui::Ui, n: &mut T, prefix: &str) -> egui::Response {
    ui.add(
        egui::DragValue::new(n)
            .speed(0.1)
            .max_decimals(3)
            .prefix(prefix),
    )
}

fn xy<T: egui::emath::Numeric>(ui: &mut egui::Ui, x: &mut T, y: &mut T) -> bool {
    (num(ui, x, "X ") | num(ui, y, "Y ")).changed()
}

fn xyz<T: egui::emath::Numeric>(ui: &mut egui::Ui, x: &mut T, y: &mut T, z: &mut T) -> bool {
    (num(ui, x, "X ") | num(ui, y, "Y ") | num(ui, z, "Z ")).changed()
}

fn udim_edit<S: egui::emath::Numeric, O: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    scale: &mut S,
    offset: &mut O,
) -> bool {
    (num(ui, scale, "Scale ") | num(ui, offset, "Offset ")).changed()
}

fn enum_combo<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    id_salt: &str,
    selected_text: impl Into<egui::WidgetText>,
    items: impl IntoIterator<Item = (T, String)>,
    value: &mut T,
) -> bool {
    let before = *value;
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(selected_text)
        .show_ui(ui, |ui| {
            for (item, name) in items {
                ui.selectable_value(value, item, name);
            }
        });
    *value != before
}
