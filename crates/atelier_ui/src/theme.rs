use egui::{Color32, CornerRadius, Margin, Stroke};

#[derive(Clone)]
pub struct Palette {
    pub dark: bool,

    pub background: Color32,
    pub text: Color32,

    pub accent: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            dark: true,
            background: Color32::from_gray(27),
            text: Color32::from_gray(225),
            accent: Color32::from_rgb(0x02, 0xEE, 0x9F),
            warning: Color32::from_rgb(0xF2, 0xB5, 0x44),
            danger: Color32::from_rgb(0xF0, 0x5A, 0x5A),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            background: Color32::from_gray(245),
            text: Color32::from_gray(30),
            accent: Color32::from_rgb(0x00, 0xA0, 0x70),
            warning: Color32::from_rgb(0xB8, 0x7A, 0x00),
            danger: Color32::from_rgb(0xD0, 0x3A, 0x3A),
        }
    }

    pub fn raise(&self, steps: i16) -> Color32 {
        let steps = if self.dark { steps } else { -steps };
        let shift = |channel: u8| (i16::from(channel) + steps).clamp(0, 255) as u8;
        let [r, g, b, _] = self.background.to_array();
        Color32::from_rgb(shift(r), shift(g), shift(b))
    }

    pub fn surface(&self) -> Color32 {
        self.raise(8)
    }

    pub fn sunken(&self) -> Color32 {
        self.raise(-11)
    }

    pub fn control(&self) -> Color32 {
        self.raise(25)
    }

    pub fn control_hovered(&self) -> Color32 {
        self.raise(35)
    }

    pub fn control_active(&self) -> Color32 {
        self.raise(45)
    }

    pub fn control_fill(&self, response: &egui::Response) -> Color32 {
        if response.is_pointer_button_down_on() || response.has_focus() {
            self.control_active()
        } else if response.hovered() {
            self.control_hovered()
        } else {
            self.control()
        }
    }

    pub fn weak_text(&self) -> Color32 {
        lerp(self.text, self.background, 0.45)
    }

    pub fn selection(&self) -> Color32 {
        lerp(self.accent, self.background, 0.65)
    }

    pub fn on(&self, fill: Color32) -> Color32 {
        if perceived_lightness(fill) > 0.5 {
            lerp(fill, Color32::BLACK, 0.85)
        } else {
            Color32::WHITE
        }
    }

    pub fn on_accent(&self) -> Color32 {
        self.on(self.accent)
    }

    pub fn tone_hovered(&self, color: Color32) -> Color32 {
        lerp(color, self.text, 0.15)
    }

    pub fn tone_active(&self, color: Color32) -> Color32 {
        lerp(color, self.text, 0.3)
    }

    pub fn divider(&self) -> Color32 {
        let amount = if self.dark { 0.6 } else { 0.15 };
        lerp(self.background, Color32::BLACK, amount)
    }
}

pub fn lerp(initial: Color32, goal: Color32, alpha: f32) -> Color32 {
    let lerp = |initial: u8, goal: u8| {
        (f32::from(initial) + (f32::from(goal) - f32::from(initial)) * alpha).round() as u8
    };

    Color32::from_rgb(
        lerp(initial.r(), goal.r()),
        lerp(initial.g(), goal.g()),
        lerp(initial.b(), goal.b()),
    )
}

fn perceived_lightness(color: Color32) -> f32 {
    (0.299 * f32::from(color.r()) + 0.587 * f32::from(color.g()) + 0.114 * f32::from(color.b()))
        / 255.0
}

#[derive(Clone)]
pub struct Theme {
    pub colors: Palette,

    pub control_height: f32,
    pub row_height: f32,
    pub spacing: f32,
    pub table_split: f32,

    pub divider_width: f32,
    pub radius: u8,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            colors: Palette::dark(),
            control_height: 24.0,
            row_height: 26.0,
            spacing: 6.0,
            table_split: 1.0 / 3.0,
            divider_width: 1.0,
            radius: 4,
        }
    }
}

impl Theme {
    pub fn of_ctx(ctx: &egui::Context) -> Self {
        ctx.data(|data| data.get_temp::<Self>(egui::Id::NULL))
            .unwrap_or_default()
    }

    pub fn of(ui: &egui::Ui) -> Self {
        Self::of_ctx(ui.ctx())
    }

    pub fn install(&self, ctx: &egui::Context) {
        let c = &self.colors;
        let radius = self.corner_radius();

        ctx.style_mut(|style| {
            style.animation_time = 0.0;
            style.compact_menu_style = true;

            // Why the fuck would you ever want this
            style.interaction.selectable_labels = false;

            let p = self.spacing;
            let s = &mut style.spacing;
            s.interact_size.y = self.control_height;
            s.button_padding = egui::vec2(p, 0.0);
            s.item_spacing = egui::vec2(p, p);
            s.icon_spacing = p;
            s.indent = p * 3.0;
            s.menu_spacing = p;
            s.menu_margin = Margin::same(p as i8);
            s.window_margin = Margin::same(p as i8);
            s.icon_width = self.control_height * 0.7;
            s.icon_width_inner = s.icon_width * 0.5;
            s.combo_height = self.row_height * 10.0;
            s.tooltip_width = 320.0;

            style.visuals = if c.dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            };
            let v = &mut style.visuals;

            v.panel_fill = c.background;
            v.window_fill = c.surface();
            v.faint_bg_color = c.surface();
            v.extreme_bg_color = c.sunken();
            v.text_edit_bg_color = Some(c.sunken());

            v.window_corner_radius = radius;
            v.menu_corner_radius = radius;
            v.window_stroke = self.divider_stroke();
            v.window_shadow = egui::Shadow::NONE;
            v.popup_shadow = egui::Shadow::NONE;

            v.weak_text_color = Some(c.weak_text());
            v.hyperlink_color = c.accent;
            v.warn_fg_color = c.warning;
            v.error_fg_color = c.danger;

            v.selection.bg_fill = c.selection();
            v.selection.stroke = Stroke::new(0.0, c.text);

            v.button_frame = true;
            v.widgets.noninteractive.bg_stroke = self.divider_stroke();
            v.widgets.noninteractive.fg_stroke.color = c.text;

            for (w, fill) in [
                (&mut v.widgets.inactive, c.control()),
                (&mut v.widgets.hovered, c.control_hovered()),
                (&mut v.widgets.active, c.control_active()),
                (&mut v.widgets.open, c.control_active()),
            ] {
                w.bg_fill = fill;
                w.weak_bg_fill = fill;
                w.bg_stroke = Stroke::NONE;
                w.fg_stroke = Stroke::new(1.0, c.text);
                w.corner_radius = radius;
                w.expansion = 0.0;
            }
        });

        ctx.data_mut(|data| data.insert_temp(egui::Id::NULL, self.clone()));
    }

    pub fn corner_radius(&self) -> CornerRadius {
        CornerRadius::same(self.radius)
    }

    pub fn divider_stroke(&self) -> Stroke {
        Stroke::new(self.divider_width, self.colors.divider())
    }

    pub fn divider_margin(&self) -> i8 {
        self.divider_width.round() as i8
    }

    pub fn interact_margin(&self) -> Margin {
        Margin::symmetric(self.spacing as i8, 0)
    }

    pub fn frame(&self) -> egui::Frame {
        egui::Frame::new()
            .fill(self.colors.background)
            .inner_margin(self.spacing)
    }
}
