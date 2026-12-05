use std::borrow::Cow;

pub struct Menu<'a> {
    label: Cow<'a, String>,
    items: Vec<Item>,
}

pub enum Item {
    Action {},
    Separator,
    Submenu(Vec<Item>),
}
