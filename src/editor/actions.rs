pub mod edit;
pub mod help;

use crate::editor::{Editor, Session};

pub struct Action {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub icon: Option<&'static str>,
    pub shortcuts: &'static [egui::KeyboardShortcut],
    pub enabled: fn(&Session) -> bool,
    pub active: fn(&Session) -> bool,
    pub run: fn(&mut Editor),
}

fn always(_: &Session) -> bool {
    true
}

fn never(_: &Session) -> bool {
    false
}

fn nothing(_: &mut Editor) {}

impl Action {
    pub const BASE: Self = Self {
        id: "",
        label: "",
        description: "",
        icon: None,
        shortcuts: &[],
        enabled: always,
        active: never,
        run: nothing,
    };

    pub fn button(&self, ui: &mut egui::Ui, session: &Session) -> bool {
        let mut button = egui::Button::new(self.label).selected((self.active)(session));
        if let Some(shortcut) = self.shortcuts.first() {
            button = button.shortcut_text(ui.ctx().format_shortcut(shortcut));
        }

        let response = ui.add_enabled((self.enabled)(session), button);
        let response = if self.description.is_empty() {
            response
        } else {
            response.on_hover_text(self.description)
        };
        response.clicked()
    }
}

pub struct Actions(Vec<&'static Action>);

impl Default for Actions {
    fn default() -> Self {
        let all: Vec<&'static Action> = [edit::ACTIONS, help::ACTIONS]
            .into_iter()
            .flatten()
            .copied()
            .collect();

        debug_assert!(
            all.iter()
                .enumerate()
                .all(|(i, a)| all[..i].iter().all(|b| b.id != a.id)),
            "duplicate action id"
        );

        Self(all)
    }
}

impl Actions {
    pub fn get(&self, id: &str) -> Option<&'static Action> {
        self.0.iter().copied().find(|action| action.id == id)
    }

    pub fn all(&self) -> impl Iterator<Item = &'static Action> + '_ {
        self.0.iter().copied()
    }
}
