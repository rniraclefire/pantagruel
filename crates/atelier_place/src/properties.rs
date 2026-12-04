use crate::Place;

impl Place {
    pub fn get(&self, id: ree::InstanceId, name: ree::NameId) -> Option<ree::Value> {
        let engine = &self.emulator.engine;
        let getter = engine
            .behaviors
            .borrow()
            .find_getter(&engine.reflection, self.dom().class_of(id), name)
            .cloned();

        match getter {
            Some(getter) => getter(&self.emulator.lua, engine, id)
                .ok()
                .map(|value| ree::lua::convert::from_lua(&value)),
            None => self.dom().raw_get(id, name).cloned(),
        }
    }

    pub fn set(
        &self,
        id: ree::InstanceId,
        name: ree::NameId,
        value: ree::Value,
    ) -> anyhow::Result<()> {
        let engine = &self.emulator.engine;
        let lua = &self.emulator.lua;
        let setter = engine
            .behaviors
            .borrow()
            .find_setter(&engine.reflection, self.dom().class_of(id), name)
            .cloned();

        let Some(setter) = setter else {
            ree::instance::raw_set(
                &mut self.state_mut(),
                self.reflection(),
                &self.hooks(),
                id,
                name,
                value,
            );
            return Ok(());
        };

        let value = ree::lua::convert::to_lua(lua, engine, &value)
            .map_err(|error| anyhow::anyhow!("{error}"))?;

        setter(lua, engine, id, value).map_err(|flow| anyhow::anyhow!("{flow:?}"))
    }

    pub fn set_parent(
        &self,
        id: ree::InstanceId,
        parent: Option<ree::InstanceId>,
    ) -> anyhow::Result<()> {
        ree::instance::set_parent(
            &mut self.state_mut(),
            self.reflection(),
            &self.hooks(),
            id,
            parent,
        )
        .map_err(|error| anyhow::anyhow!("couldn't set parent: {error:?}"))
    }
}
