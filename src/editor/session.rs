use crate::{
    editor::{
        actions::{Action, Actions},
        commands::Command,
    },
    graphics::Graphics,
    place::Place,
};

pub struct Session {
    pub ctx: egui::Context,
    pub place: Place,
    pub selection: Vec<ree::InstanceId>,
    pub graphics: Graphics,
    pub actions: Actions,
}

pub enum Request {
    Rename(ree::InstanceId),
    Insert(ree::InstanceId),
    PickInstance(PropertyTarget),
}

#[derive(Clone)]
pub struct PropertyTarget {
    pub id: ree::InstanceId,
    pub property: ree::NameId,
    pub label: String,
    pub class: Box<str>,
}

pub struct DraggedInstances(pub Vec<ree::InstanceId>);

#[derive(Default)]
pub struct Outbox {
    pub actions: Vec<&'static Action>,
    pub commands: Vec<Command>,
    requests: Vec<Request>,
    incoming: Vec<Request>,
}

impl Outbox {
    pub fn trigger(&mut self, action: &'static Action) {
        self.actions.push(action);
    }

    pub fn command(&mut self, command: Command) {
        self.commands.push(command);
    }

    pub fn request(&mut self, request: Request) {
        self.incoming.push(request);
    }

    pub fn next_frame(&mut self) {
        self.requests = std::mem::take(&mut self.incoming);
    }

    pub fn take_requests(&mut self, mut wanted: impl FnMut(&Request) -> bool) -> Vec<Request> {
        let (taken, kept) = std::mem::take(&mut self.requests)
            .into_iter()
            .partition(|request| wanted(request));
        self.requests = kept;
        taken
    }
}
