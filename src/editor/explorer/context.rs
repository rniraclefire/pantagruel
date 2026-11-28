use crate::{
    editor::{
        commands::Command,
        explorer::{Rename, insert::InsertPicker},
    },
    place::Place,
};

pub fn context_menu(
    ui: &mut egui::Ui,
    place: &Place,
    selection: &[ree::InstanceId],
    commands: &mut Vec<Command>,
    rename: &mut Option<Rename>,
    insert: &mut Option<InsertPicker>,
    id: ree::InstanceId,
) {
    let targets = if selection.contains(&id) {
        selection.to_vec()
    } else {
        vec![id]
    };

    if ui.button("Cut").clicked() {
        // TODO
    }

    if ui.button("Copy").clicked() {
        // TODO
    }

    ui.menu_button("Copy As", |ui| {
        if ui.button("Copy Path").clicked() {
            ui.ctx().copy_text(place.full_name(id));
        }

        if ui.button("Copy as JSON").clicked() {
            // TODO
        }
    });

    if ui.button("Paste Into").clicked() {
        // TODO
    }

    if ui.button("Paste Into Original").clicked() {
        // TODO
    }

    ui.separator();

    if ui.button("Duplicate").clicked() {
        // TODO
    }

    if ui.button("Rename").clicked() {
        *rename = Some(Rename {
            id,
            text: place.name(id),
            focus: true,
        });
    }

    if ui.button("Delete").clicked() {
        commands.push(Command::Delete(targets));
    }

    ui.separator();

    if ui.button("Insert").clicked() {
        let pos = ui.ctx().pointer_interact_pos().unwrap_or_default();
        *insert = Some(InsertPicker::new(id, pos));
    }

    ui.separator();

    ui.menu_button("Select", |ui| {
        if ui.button("Children").clicked() {
            // TODO
        }

        if ui.button("Descendants").clicked() {
            // TODO
        }
    });

    if ui.button("Expand All").clicked() {
        // TODO
    }

    if ui.button("Collapse All").clicked() {
        // TODO
    }

    ui.separator();

    let class_name = &place.class_name(id);
    if ui.button("Open Documentation").clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(format!(
            "https://create.roblox.com/docs/reference/engine/classes/{class_name}"
        )));
    }

    if ui.button("Open API Reference").clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(format!(
            "https://robloxapi.github.io/ref/class/{class_name}.html"
        )));
    }
}
