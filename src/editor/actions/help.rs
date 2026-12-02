use crate::editor::{Editor, actions::Action};

fn open_for_selection(editor: &mut Editor, class_url: impl Fn(&str) -> String, fallback: &str) {
    let url = match editor.session.selection.first() {
        Some(&id) => class_url(editor.session.place.class_name(id)),
        None => fallback.to_owned(),
    };
    editor.session.ctx.open_url(egui::OpenUrl::new_tab(url));
}

fn open_documentation(editor: &mut Editor) {
    open_for_selection(
        editor,
        |class| format!("https://create.roblox.com/docs/reference/engine/classes/{class}"),
        "https://create.roblox.com/docs",
    );
}

fn open_api_reference(editor: &mut Editor) {
    open_for_selection(
        editor,
        |class| format!("https://robloxapi.github.io/ref/class/{class}.html"),
        "https://robloxapi.github.io/",
    );
}

pub static OPEN_DOCUMENTATION: Action = Action {
    id: "help.documentation",
    label: "Open Documentation",
    run: open_documentation,
    ..Action::BASE
};

pub static OPEN_API_REFERENCE: Action = Action {
    id: "help.api_reference",
    label: "Open API Reference",
    run: open_api_reference,
    ..Action::BASE
};

pub static ACTIONS: &[&Action] = &[&OPEN_DOCUMENTATION, &OPEN_API_REFERENCE];
