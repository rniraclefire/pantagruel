use std::{
    cell::{Ref, RefMut},
    path::Path,
};

pub mod datatypes;
mod properties;
mod save;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct DomVersion {
    pub structure: u64,
    pub write: u64,
    pub name: u32,
}

pub struct Place {
    emulator: ree::Emulator,
}

impl Place {
    pub fn open(path: &Path, options: ree::Options) -> anyhow::Result<Self> {
        let engine = ree::Engine::new(options).map_err(anyhow::Error::msg)?;
        let emulator = ree::Emulator::start(engine, &ree::mount::ProjectSpec::default())
            .map_err(anyhow::Error::msg)?;
        let place = Self { emulator };

        ree::project::load_snapshot(place.engine(), path, place.world().game)
            .map_err(anyhow::Error::msg)?;

        Ok(place)
    }

    pub fn engine(&self) -> &ree::Engine {
        &self.emulator.engine
    }

    pub fn reflection(&self) -> &ree::Reflection {
        &self.engine().reflection
    }

    pub fn world(&self) -> ree::World {
        self.engine().world()
    }

    pub fn state_mut(&self) -> RefMut<'_, ree::State> {
        self.engine().state.borrow_mut()
    }

    pub fn hooks(&self) -> Ref<'_, ree::Hooks> {
        self.engine().hooks.borrow()
    }

    pub fn dom(&self) -> Ref<'_, ree::Dom> {
        Ref::map(self.engine().state.borrow(), |state| &state.dom)
    }

    pub fn dom_version(&self) -> DomVersion {
        let dom = self.dom();
        DomVersion {
            structure: dom.structure_version,
            write: dom.write_version,
            name: dom.name_version,
        }
    }
}
