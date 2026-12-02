use crate::editor::{
    Session,
    actions::{Action, Actions},
    menus::{Menu, MenuBar, MenuItem},
};
use std::{
    collections::HashMap,
    str::FromStr,
    sync::{Arc, mpsc},
};

pub struct NativeMenu {
    _menu: muda::Menu,
    items: HashMap<&'static str, (muda::MenuItem, &'static Action)>,
    events: mpsc::Receiver<String>,
}

fn accelerator(shortcut: &egui::KeyboardShortcut) -> Option<muda::accelerator::Accelerator> {
    if shortcut.modifiers.is_none() {
        return None;
    }

    let mut text = String::new();

    if shortcut.modifiers.command {
        text.push_str("CmdOrCtrl+");
    }

    if shortcut.modifiers.shift {
        text.push_str("Shift+");
    }

    if shortcut.modifiers.alt {
        text.push_str("Alt+");
    }

    text.push_str(shortcut.logical_key.name());

    muda::accelerator::Accelerator::from_str(&text).ok()
}

fn submenu(
    menu: &Menu,
    items: &mut HashMap<&'static str, (muda::MenuItem, &'static Action)>,
) -> anyhow::Result<muda::Submenu> {
    let sub = muda::Submenu::new(&menu.label, true);
    for item in &menu.items {
        match item {
            MenuItem::Action(action) => {
                let native = muda::MenuItem::with_id(
                    action.id,
                    action.label,
                    true,
                    action.shortcuts.first().and_then(accelerator),
                );
                sub.append(&native)?;
                items.insert(action.id, (native, *action));
            }
            MenuItem::Separator => sub.append(&muda::PredefinedMenuItem::separator())?,
            MenuItem::Submenu(child) => sub.append(&submenu(child, items)?)?,
        }
    }
    Ok(sub)
}

impl NativeMenu {
    pub fn new(bar: &MenuBar, ctx: &egui::Context) -> anyhow::Result<Self> {
        let menu = muda::Menu::new();
        let mut items = HashMap::new();

        let app = muda::Submenu::with_items(
            "Pantagruel",
            true,
            &[
                &muda::PredefinedMenuItem::about(
                    Some("Pantagruel"),
                    Some(
                        muda::AboutMetadataBuilder::new()
                            .name(Some("Pantagruel"))
                            .copyright(Some("Copyright © 2026 Brooke Nguyen"))
                            .version(Some(env!("CARGO_PKG_VERSION")))
                            .website_label(Some("Pantagruel at Team Fireworks"))
                            .website(Some("https://pantagruel.teamfireworks.org/"))
                            .license(Some(include_str!("../../LICENSE")))
                            .build(),
                    ),
                ),
                &muda::PredefinedMenuItem::separator(),
                &muda::PredefinedMenuItem::hide(None),
                &muda::PredefinedMenuItem::hide_others(None),
                &muda::PredefinedMenuItem::separator(),
                &muda::PredefinedMenuItem::quit(None),
            ],
        )?;
        menu.append(&app)?;

        for entry in &bar.menus {
            menu.append(&submenu(entry, &mut items)?)?;
        }

        menu.init_for_nsapp();

        let (sender, events) = mpsc::channel();
        let ctx = ctx.clone();
        muda::MenuEvent::set_event_handler(Some(Arc::new(move |event: muda::MenuEvent| {
            let _ = sender.send(event.id.0);
            ctx.request_repaint();
        })));

        Ok(Self {
            _menu: menu,
            items,
            events,
        })
    }

    pub fn sync(&self, session: &Session) {
        for (item, action) in self.items.values() {
            let enabled = (action.enabled)(session);
            if item.is_enabled() != enabled {
                item.set_enabled(enabled);
            }
        }
    }

    pub fn clicked(&self, actions: &Actions) -> Vec<&'static Action> {
        self.events
            .try_iter()
            .filter_map(|id| actions.get(&id))
            .collect()
    }
}
