mod camera;
mod render_thread;
mod scene;
mod texture;
mod view;

use crate::editor::dock::{Panel, PanelContext};
use camera::Freecam;
use render_thread::RenderThread;
use ror::scene::Scene;
use scene::SceneCache;
use std::sync::Arc;
use texture::Texture;

#[derive(Default)]
pub struct Viewport {
    camera: Option<Freecam>,
    scene: SceneCache,
    thread: Option<RenderThread>,
    submitted: Option<(Arc<Scene>, [u32; 2])>,
    texture: Texture,
}

impl Panel for Viewport {
    fn title(&self) -> egui::WidgetText {
        "Viewport".into()
    }

    fn ui(&mut self, ctx: &mut PanelContext<'_>) {
        let ui = &mut *ctx.ui;
        let place = &ctx.session.place;
        let graphics = &ctx.session.graphics;

        let (rect, response) = egui::Frame::new()
            .inner_margin(ui.spacing().window_margin)
            .show(ui, |ui| {
                ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag())
            })
            .inner;

        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }

        let camera = self.camera.get_or_insert_with(|| Freecam::new(place));
        let moved = camera.update(ui, &response);
        let view = view::request(ui, rect, &camera.view());
        let size = [view.width, view.height];

        let cached = self.scene.get(place, ui.ctx());
        let animated = cached.animated();
        let scene = if animated {
            cached.at_time(ui.input(|i| i.time) as f32)
        } else {
            cached.scene.clone()
        };

        let thread = self
            .thread
            .get_or_insert_with(|| RenderThread::new(graphics.renderer.clone(), ui.ctx().clone()));

        let changed = moved
            || self
                .submitted
                .as_ref()
                .is_none_or(|(last, last_size)| !Arc::ptr_eq(last, &scene) || *last_size != size);

        if changed {
            thread.submit(scene.clone(), view);
            self.submitted = Some((scene, size));
        }

        match thread.latest() {
            Some(Ok(frame)) => self.texture.present(frame, graphics),
            Some(Err(error)) => log::error!("render failed: {error:#}"),
            None => {}
        }

        self.texture.paint(ui, rect);

        if animated {
            ui.ctx().request_repaint();
        }
    }
}
