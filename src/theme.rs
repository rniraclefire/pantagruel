#[derive(Clone)]
pub struct Theme {
    pub control_height: f32,
    pub row_height: f32,
    pub toolbar_height: f32,
    pub button_padding: egui::Vec2,
    pub border: egui::Color32,
    pub gap: f32,

    pub property_name_split: f32,
    pub insert_picker_width: f32,
    pub insert_picker_max_height: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            control_height: 20.0,
            row_height: 24.0,
            toolbar_height: 28.0,
            button_padding: egui::vec2(6.0, 2.0),
            border: egui::Color32::from_gray(10),
            gap: 1.0,

            property_name_split: 1.0 / 3.0,
            insert_picker_width: 260.0,
            insert_picker_max_height: 300.0,
        }
    }
}

impl Theme {
    pub fn apply(&self, ctx: &egui::Context) {
        ctx.style_mut(|style| {
            style.spacing.interact_size.y = self.control_height;
            style.spacing.button_padding = self.button_padding;
            style.compact_menu_style = true;
            style.visuals.widgets.noninteractive.bg_stroke = self.border_stroke();
        });
        ctx.data_mut(|data| data.insert_temp(egui::Id::NULL, self.clone()));
    }

    pub fn of(ui: &egui::Ui) -> Self {
        Self::of_ctx(ui.ctx())
    }

    pub fn of_ctx(ctx: &egui::Context) -> Self {
        ctx.data(|data| data.get_temp::<Self>(egui::Id::NULL))
            .unwrap_or_default()
    }

    pub fn border_stroke(&self) -> egui::Stroke {
        egui::Stroke::new(self.gap, self.border)
    }

    pub fn gap_margin(&self) -> i8 {
        self.gap.round() as i8
    }

    // as TextEdit ignores button_padding...
    pub fn text_margin(&self) -> egui::Margin {
        egui::Margin::symmetric(
            self.button_padding.x.round() as i8,
            self.button_padding.y.round() as i8,
        )
    }
}
