use crate::editor::{
    Session,
    actions::{Action, edit, help},
};

pub struct Menu {
    pub label: String,
    pub items: Vec<MenuItem>,
}

pub enum MenuItem {
    Action(&'static Action),
    Separator,
    Submenu(Menu),
}

pub struct MenuBar {
    pub menus: Vec<Menu>,
}

impl Default for MenuBar {
    fn default() -> Self {
        use MenuItem as M;

        let menu = |label: &str, items: Vec<MenuItem>| Menu {
            label: label.into(),
            items,
        };

        Self {
            menus: vec![
                menu("File", vec![]),
                menu(
                    "Edit",
                    vec![
                        M::Action(&edit::RENAME),
                        M::Action(&edit::DELETE),
                        M::Separator,
                        M::Action(&edit::INSERT),
                        M::Separator,
                        M::Action(&edit::COPY_PATH),
                    ],
                ),
                menu("Window", vec![]),
                menu("Plugins", vec![]),
                menu(
                    "Help",
                    vec![
                        M::Action(&help::OPEN_DOCUMENTATION),
                        M::Action(&help::OPEN_API_REFERENCE),
                    ],
                ),
            ],
        }
    }
}

impl MenuBar {
    pub fn show(&self, ui: &mut egui::Ui, session: &Session, clicked: &mut Vec<&'static Action>) {
        egui::MenuBar::new().ui(ui, |ui| {
            for menu in &self.menus {
                ui.menu_button(&menu.label, |ui| {
                    show_items(ui, &menu.items, session, clicked)
                });
            }
        });
    }
}

pub fn explorer_context() -> Vec<MenuItem> {
    use MenuItem as M;
    vec![
        M::Action(&edit::COPY_PATH),
        M::Separator,
        M::Action(&edit::RENAME),
        M::Action(&edit::DELETE),
        M::Separator,
        M::Action(&edit::INSERT),
        M::Separator,
        M::Action(&help::OPEN_DOCUMENTATION),
        M::Action(&help::OPEN_API_REFERENCE),
    ]
}

pub fn show_items(
    ui: &mut egui::Ui,
    items: &[MenuItem],
    session: &Session,
    clicked: &mut Vec<&'static Action>,
) {
    for item in items {
        match item {
            MenuItem::Action(action) => {
                if action.button(ui, session) {
                    clicked.push(*action);
                }
            }
            MenuItem::Separator => {
                ui.separator();
            }
            MenuItem::Submenu(menu) => {
                ui.menu_button(&menu.label, |ui| {
                    show_items(ui, &menu.items, session, clicked)
                });
            }
        }
    }
}
