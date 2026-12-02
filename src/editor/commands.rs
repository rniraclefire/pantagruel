use crate::editor::Session;

pub enum Command {
    Select(Vec<ree::InstanceId>),
    SetProperty {
        id: ree::InstanceId,
        name: ree::NameId,
        value: ree::Value,
    },
    Rename {
        id: ree::InstanceId,
        name: String,
    },
    Insert {
        parent: ree::InstanceId,
        class: String,
    },
    Delete(Vec<ree::InstanceId>),
    Reparent {
        ids: Vec<ree::InstanceId>,
        parent: ree::InstanceId,
    },
}

impl Command {
    pub fn run(self, session: &mut Session) -> anyhow::Result<()> {
        match self {
            Self::Select(ids) => session.selection = ids,
            Self::SetProperty { id, name, value } => session.place.set(id, name, value)?,
            Self::Rename { id, name } => session.place.rename(id, &name)?,
            Self::Insert { parent, class } => {
                let id = session.place.insert(parent, &class)?;
                session.selection = vec![id];
            }
            Self::Delete(ids) => {
                let result = session.place.delete(&ids);
                let place = &session.place;
                session.selection.retain(|&id| place.is_in_game(id));
                result?;
            }
            Self::Reparent { ids, parent } => session.place.reparent(&ids, parent)?,
        }

        Ok(())
    }
}
