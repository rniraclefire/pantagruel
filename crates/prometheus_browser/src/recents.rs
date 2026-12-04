use crate::recents::place::RecentPlace;
use std::{path::PathBuf, time::SystemTime};

pub mod place;
pub mod view;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Recents {
    places: Vec<place::RecentPlace>,
}

impl Recents {
    const KEY: &str = "recents";
    const LIMIT: usize = 50;

    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        storage
            .and_then(|storage| eframe::get_value(storage, Self::KEY))
            .unwrap_or_default()
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, Self::KEY, self);
    }

    pub fn places(&self) -> &[RecentPlace] {
        &self.places
    }

    pub fn get_mut(&mut self, path: &std::path::Path) -> Option<&mut RecentPlace> {
        self.places.iter_mut().find(|place| place.path == path)
    }

    pub fn opened(&mut self, path: PathBuf, name: String) {
        let now = SystemTime::now();
        let size = RecentPlace::read_size(&path);
        let place = match self.places.iter().position(|place| place.path == path) {
            Some(index) => {
                let mut place = self.places.remove(index);
                place.name = name;
                place.modified = now;
                place.size = size;
                place
            }

            None => RecentPlace {
                path,
                name,
                modified: now,
                pinned: false,
                thumbnail: None,
                size,
            },
        };

        self.places.insert(0, place);

        let mut unpinned = 0;
        self.places.retain(|place| {
            if place.pinned {
                return true;
            }
            unpinned += 1;
            unpinned <= Self::LIMIT
        });
    }

    pub fn remove(&mut self, path: &std::path::Path) {
        self.places.retain(|place| place.path != path);
    }

    pub fn prune_missing(&mut self) {
        self.places.retain(|place| place.path.exists());
    }
}
