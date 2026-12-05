use atelier_ui::text_field::TextField;

pub struct ValueEditor<'a> {
    pub label: &'a String,
    pub value: &'a mut ree::Value,
    pub editor: &'a mut crate::Editor,
}

impl egui::Widget for &mut ValueEditor<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        match &mut self.value {
            ree::Value::Bool(v) => ui.checkbox(v, ()),

            ree::Value::Color3(v) => {
                let mut rgb = [v.r, v.g, v.b];
                let response = ui.color_edit_button_rgb(&mut rgb);
                [v.r, v.g, v.b] = rgb;
                response
            }

            ree::Value::Number(v) => ui.add(egui::DragValue::new(v)),

            ree::Value::Vector2(v) => {
                ui.add(egui::DragValue::new(&mut v.x).prefix("X "))
                    | ui.add(egui::DragValue::new(&mut v.y).prefix("Y "))
            }

            ree::Value::Vector3(v) => {
                ui.add(egui::DragValue::new(&mut v.x).prefix("X "))
                    | ui.add(egui::DragValue::new(&mut v.y).prefix("Y "))
                    | ui.add(egui::DragValue::new(&mut v.z).prefix("Z "))
            }

            ree::Value::UDim(v) => {
                ui.add(egui::DragValue::new(&mut v.scale).prefix("S"))
                    | ui.add(
                        egui::DragValue::new(&mut v.offset)
                            .prefix("O")
                            .fixed_decimals(0),
                    )
            }

            ree::Value::EnumItem(v) => {
                let reflection = self.editor.place.reflection();

                let info = reflection.enum_item_info(*v);
                let items = reflection.enums[info.enum_type as usize]
                    .items
                    .iter()
                    .map(|&item| (item, reflection.enum_item_info(item).name.to_string()));

                let before = *v;

                let mut response = egui::ComboBox::from_id_salt(&self.label)
                    .selected_text(info.name.as_ref())
                    .show_ui(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for item in items {
                            ui.selectable_value(v, item.0, item.1);
                        }
                    })
                    .response;

                if *v != before {
                    response.mark_changed();
                }

                response
            }

            ree::Value::String(v) => {
                let id = ui.next_auto_id();
                let mut buffer = ui
                    .data(|d| d.get_temp::<String>(id))
                    .unwrap_or_else(|| v.to_string());

                let response = ui.add(TextField::new(&mut buffer));

                if response.lost_focus() {
                    if !ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        *v = buffer.into();
                    }
                    ui.data_mut(|d| d.remove::<String>(id));
                } else if response.has_focus() {
                    ui.data_mut(|d| d.insert_temp(id, buffer));
                }

                response
            }

            v => ui.label(format!("{:?}", v)),
        }
    }
}
