use super::{Explorer, rows::Row};
use crate::editor::Session;

impl Explorer {
    pub(super) fn click_selection(
        &mut self,
        modifiers: egui::Modifiers,
        session: &Session,
        rows: &[Row],
        id: ree::InstanceId,
    ) -> Vec<ree::InstanceId> {
        let position = |target| rows.iter().position(|row| row.id == target);

        if modifiers.shift
            && let Some(anchor) = self.anchor
            && let (Some(a), Some(b)) = (position(anchor), position(id))
        {
            return rows[a.min(b)..=a.max(b)].iter().map(|row| row.id).collect();
        }

        self.anchor = Some(id);
        if modifiers.command {
            let mut ids = session.selection.clone();
            match ids.iter().position(|&selected| selected == id) {
                Some(index) => {
                    ids.remove(index);
                }
                None => ids.push(id),
            }
            ids
        } else {
            vec![id]
        }
    }
}
