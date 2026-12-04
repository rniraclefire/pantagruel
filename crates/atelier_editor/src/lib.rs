use atelier_place::Place;

pub struct Session {
    pub ctx: egui::Context,
    pub place: Place,
    pub selection: Vec<ree::InstanceId>,
}

pub struct Editor {
    pub place: Session,
}
