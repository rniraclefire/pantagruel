use super::Explorer;
use crate::{
    editor::{Outbox, PropertyTarget, commands::Command},
    place::Place,
};

pub(super) fn banner(ui: &mut egui::Ui, target: &PropertyTarget) -> bool {
    ui.label(format!("Click an instance for {}", target.label));
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.button("Cancel").clicked()
    })
    .inner
}

impl Explorer {
    pub(super) fn finish_pick(&mut self, place: &Place, id: ree::InstanceId, outbox: &mut Outbox) {
        let Some(target) = &self.pick else {
            return;
        };
        if !place.is_a(id, &target.class) {
            log::warn!("{} must be a {}", target.label, target.class);
            return;
        }
        outbox.command(Command::SetProperty {
            id: target.id,
            name: target.property,
            value: ree::Value::Instance(id),
        });
        self.pick = None;
    }
}
