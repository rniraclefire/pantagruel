use crate::place::{DomVersion, Place};
use ror::scene::{Playback, Scene, extract::extract, load::Document};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PREWARM: f32 = 10.0;
const REBUILD_INTERVAL: Duration = Duration::from_millis(50);

pub struct CachedScene {
    pub scene: Arc<Scene>,
    pub document: Document,
}

impl CachedScene {
    pub fn animated(&self) -> bool {
        !self.scene.particles.is_empty()
    }

    pub fn at_time(&self, time: f32) -> Arc<Scene> {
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
    cached: Option<(CachedScene, DomVersion, Instant)>,
}

impl SceneCache {
    pub fn get(&mut self, place: &Place, ctx: &egui::Context) -> &CachedScene {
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
            self.cached = Some((CachedScene { scene, document }, version, Instant::now()));
        }

        &self.cached.as_ref().expect("built above").0
    }
}

fn service(dom: &rbx_dom_weak::WeakDom, class_name: &str) -> Option<rbx_dom_weak::types::Ref> {
    dom.root()
        .children()
        .iter()
        .copied()
        .find(|&r| dom.get_by_ref(r).is_some_and(|i| i.class == class_name))
}

fn document(place: &Place) -> ror::scene::load::Document {
    let dom = place.to_weak_dom();

    let workspace = service(&dom, "Workspace");
    let lighting = service(&dom, "Lighting");
    let material_service = service(&dom, "MaterialService");

    let roots = workspace
        .and_then(|workspace| dom.get_by_ref(workspace))
        .map(|workspace| {
            workspace
                .children()
                .iter()
                .copied()
                .filter(|&r| {
                    dom.get_by_ref(r)
                        .is_some_and(|i| !matches!(&*i.class, "Terrain" | "Camera"))
                })
                .collect()
        })
        .unwrap_or_default();

    let mut document = ror::scene::load::Document::new(dom);
    document.is_place = true;
    document.roots = roots;
    document.lighting = lighting;
    document.material_service = material_service;
    document
}
