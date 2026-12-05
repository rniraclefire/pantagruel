use crate::commands::Command;
use atelier_place::Place;

pub mod chrome;
pub mod commands;
pub mod history;
pub mod panels;
pub mod view;

pub struct Editor {
    pub place: Place,
    pub commands: Vec<Command>,
    pub selection: Vec<ree::InstanceId>,
}

impl Editor {
    pub fn new(place: Place) -> Self {
        Self {
            place,
            commands: vec![],
            selection: vec![],
        }
    }

    pub fn flush_commands(&mut self) {
        for command in std::mem::take(&mut self.commands) {
            let _ = command.run(self);
        }
    }
}
