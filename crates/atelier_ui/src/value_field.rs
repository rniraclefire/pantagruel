use crate::text_field::TextField;

pub struct ValueField<'a>(pub &'a mut ree::Value);

impl egui::Widget for &mut ValueField<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        match &mut self.0 {
            ree::Value::Bool(v) => ui.checkbox(v, ()),

            ree::Value::Color3(v) => {
                let mut rgb = [v.r, v.g, v.b];
                let response = ui.color_edit_button_rgb(&mut rgb);
                [v.r, v.g, v.b] = rgb;
                response
            }

            ree::Value::Number(v) => ui.add(egui::DragValue::new(v)),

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

            _ => ui.label(format!("{:?}", self.0)),
        }
    }
}
