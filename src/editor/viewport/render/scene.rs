use super::document::document;
use crate::place::{DomVersion, Place};
use ror::scene::{Playback, Scene, extract::extract, load::Document};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PREWARM: f32 = 10.0;
const REBUILD_INTERVAL: Duration = Duration::from_millis(50);

pub struct Cached {
    pub scene: Arc<Scene>,
    pub document: Document,
}

impl Cached {
    pub fn animated(&self) -> bool {
        !self.scene.particles.is_empty()
    }

    pub fn at(&self, time: f32) -> Arc<Scene> {
        if !self.animated() {
            return self.scene.clone();
        }

        let playback = Playback {
            time,
            prewarm: PREWARM,
            ..Default::default()
        };
        let resolved = match playback.resolve(&self.document) {
            Ok(resolved) => resolved,
            Err(error) => {
                log::error!("particle playback failed: {error:#}");
                return self.scene.clone();
            }
        };

        let mut scene = (*self.scene).clone();
        resolved.apply_history(&self.document, &mut scene);
        Arc::new(scene)
    }
}

#[derive(Default)]
pub struct SceneCache {
    cached: Option<(Cached, DomVersion, Instant)>,
}

impl SceneCache {
    pub fn get(&mut self, place: &Place, ctx: &egui::Context) -> &Cached {
        let version = place.dom_version();
        let rebuild = match &self.cached {
            None => true,
            Some((_, prev, _)) if *prev == version => false,
            Some((_, _, built)) => {
                let elapsed = built.elapsed();
                if elapsed < REBUILD_INTERVAL {
                    ctx.request_repaint_after(REBUILD_INTERVAL - elapsed);
                }
                elapsed >= REBUILD_INTERVAL
            }
        };

        if rebuild {
            let document = document(place);
            let scene = Arc::new(extract(&document));
            self.cached = Some((Cached { scene, document }, version, Instant::now()));
        }

        &self.cached.as_ref().expect("built above").0
    }
}
