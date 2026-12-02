use crate::editor::{Editor, Session, actions::Action, commands::Command, session::Request};

fn has_selection(session: &Session) -> bool {
    !session.selection.is_empty()
}

fn delete(editor: &mut Editor) {
    let ids = editor.session.selection.clone();
    editor.outbox.command(Command::Delete(ids));
}

fn rename(editor: &mut Editor) {
    if let Some(&id) = editor.session.selection.last() {
        editor.outbox.request(Request::Rename(id));
    }
}

fn insert(editor: &mut Editor) {
    if let Some(&id) = editor.session.selection.last() {
        editor.outbox.request(Request::Insert(id));
    }
}

fn copy_path(editor: &mut Editor) {
    if let Some(&id) = editor.session.selection.last() {
        let path = editor.session.place.full_name(id);
        editor.session.ctx.copy_text(path);
    }
}

const DELETE_KEY: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Delete);
const BACKSPACE_KEY: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::Backspace);

// The key labelled "delete" on a Mac sends Backspace.
const DELETE_KEYS: &[egui::KeyboardShortcut] = if cfg!(target_os = "macos") {
    &[BACKSPACE_KEY, DELETE_KEY]
} else {
    &[DELETE_KEY]
};

pub static DELETE: Action = Action {
    id: "edit.delete",
    label: "Delete",
    shortcuts: DELETE_KEYS,
    enabled: has_selection,
    run: delete,
    ..Action::BASE
};

pub static RENAME: Action = Action {
    id: "edit.rename",
    label: "Rename",
    shortcuts: &[egui::KeyboardShortcut::new(
        egui::Modifiers::NONE,
        egui::Key::F2,
    )],
    enabled: has_selection,
    run: rename,
    ..Action::BASE
};

pub static INSERT: Action = Action {
    id: "edit.insert",
    label: "Insert Object",
    enabled: has_selection,
    run: insert,
    ..Action::BASE
};

pub static COPY_PATH: Action = Action {
    id: "edit.copy_path",
    label: "Copy Path",
    enabled: has_selection,
    run: copy_path,
    ..Action::BASE
};

pub static ACTIONS: &[&Action] = &[&DELETE, &RENAME, &INSERT, &COPY_PATH];
