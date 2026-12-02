use eframe::egui_wgpu::wgpu;

use super::render_thread::RenderedFrame;
use crate::graphics::Graphics;

#[derive(Default)]
pub enum Texture {
    #[default]
    Pending,
    #[expect(
        dead_code,
        reason = "need to keep RenderedFrame alive or else it's dropped"
    )]
    Available(egui::TextureId, RenderedFrame),
}

impl Texture {
    pub fn present(&mut self, frame: RenderedFrame, graphics: &Graphics) {
        let view = frame
            .texture()
            .create_view(&wgpu::TextureViewDescriptor::default());
        let device = &graphics.render_state.device;
        let mut egui_renderer = graphics.render_state.renderer.write();

        let id = match self {
            Self::Pending => {
                egui_renderer.register_native_texture(device, &view, wgpu::FilterMode::Linear)
            }
            Self::Available(id, _) => {
                egui_renderer.update_egui_texture_from_wgpu_texture(
                    device,
                    &view,
                    wgpu::FilterMode::Linear,
                    *id,
                );
                *id
            }
        };

        *self = Self::Available(id, frame);
    }

    pub fn paint(&self, ui: &egui::Ui, rect: egui::Rect) {
        if let Self::Available(id, _) = self {
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(*id, rect, uv, egui::Color32::WHITE);
        }
    }
}
