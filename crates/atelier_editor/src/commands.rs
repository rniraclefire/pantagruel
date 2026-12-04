use crate::Editor;

#[derive(Clone, Debug)]
pub enum Command {
    Insert {
        parent: ree::InstanceId,
        class: ree::ClassId,
    },

    SetSelection(Vec<ree::InstanceId>),

    SetProperty {
        id: ree::InstanceId,
        name: ree::NameId,
        value: ree::Value,
    },

    Reparent {
        ids: Vec<ree::InstanceId>,
        parent: ree::InstanceId,
    },

    Destroy(Vec<ree::InstanceId>),
}

impl Command {
    pub fn run(self, editor: &mut Editor) -> anyhow::Result<()> {
        match self {
            Self::Insert { parent, class } => {
                let child = editor.place.insert(parent, class)?;
                editor.selection = vec![child];
            }

            Self::SetSelection(selection) => editor.selection = selection,

            Self::SetProperty { id, name, value } => {
                editor.place.set(id, name, value)?;
            }

            Self::Reparent { ids, parent } => editor.place.reparent(&ids, parent)?,

            Self::Destroy(ids) => {
                editor.place.delete(&ids)?;
                editor.selection.retain(|id| editor.place.is_in_game(*id));
            }
        };

        Ok(())
    }
}
