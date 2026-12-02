pub mod actions;
pub mod commands;
pub mod dock;
pub mod menus;
#[cfg(target_os = "macos")]
pub mod native_menu;
pub mod panels;
pub mod session;
pub mod status;

use crate::{graphics::Graphics, place::Place, theme::Theme};
use actions::Actions;
use dock::{Dock, DockBehavior, default_dock};
use log::warn;
use menus::MenuBar;
pub use session::{DraggedInstances, Outbox, PropertyTarget, Request, Session};

pub struct Editor {
    pub dock: Dock,
    pub menu_bar: MenuBar,
    pub session: Session,
    pub outbox: Outbox,
    #[cfg(target_os = "macos")]
    pub native_menu: Option<native_menu::NativeMenu>,
}

impl Editor {
    pub fn new(place: Place, graphics: Graphics, ctx: egui::Context) -> Self {
        let menu_bar = MenuBar::default();
        let session = Session {
            ctx,
            place,
            selection: vec![],
            graphics,
            actions: Actions::default(),
        };

        #[cfg(target_os = "macos")]
        let native_menu = match native_menu::NativeMenu::new(&menu_bar, &session.ctx) {
            Ok(menu) => Some(menu),
            Err(err) => {
                warn!("native menu unavailable: {err:#}");
                None
            }
        };

        Self {
            dock: default_dock(),
            menu_bar,
            session,
            outbox: Outbox::default(),
            #[cfg(target_os = "macos")]
            native_menu,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        self.shortcuts(ctx);

        #[cfg(target_os = "macos")]
        let native = self.native_menu.is_some();
        #[cfg(not(target_os = "macos"))]
        let native = false;

        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.native_menu {
            menu.sync(&self.session);
            let clicked = menu.clicked(&self.session.actions);
            self.outbox.actions.extend(clicked);
        }

        egui::TopBottomPanel::top("editor_top_bar")
            .show_separator_line(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if !native {
                        self.menu_bar
                            .show(ui, &self.session, &mut self.outbox.actions);
                    }
                });
            });

        egui::TopBottomPanel::bottom("editor_status")
            .show_separator_line(false)
            .show(ctx, status::show);

        let theme = Theme::of_ctx(ctx);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .inner_margin(egui::Margin::ZERO)
                    .outer_margin(egui::Margin::symmetric(0, theme.gap_margin())),
            )
            .show(ctx, |ui| {
                let mut behavior = DockBehavior {
                    session: &self.session,
                    outbox: &mut self.outbox,
                    theme: &theme,
                };
                self.dock.ui(&mut behavior, ui);
            });

        for action in std::mem::take(&mut self.outbox.actions) {
            (action.run)(self);
        }

        for command in std::mem::take(&mut self.outbox.commands) {
            if let Err(err) = command.run(&mut self.session) {
                warn!("error while running command: {err}");
            }
        }

        self.outbox.next_frame();
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.wants_keyboard_input();

        for action in self.session.actions.all() {
            for shortcut in action.shortcuts {
                if typing && shortcut.modifiers.is_none() {
                    continue;
                }
                if (action.enabled)(&self.session)
                    && ctx.input_mut(|i| i.consume_shortcut(shortcut))
                {
                    self.outbox.actions.push(action);
                    break;
                }
            }
        }
    }
}
