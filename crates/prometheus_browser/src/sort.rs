#[derive(Default, Clone, Copy, PartialEq)]
pub enum Sort {
    #[default]
    Modified,
    Created,
    Name,
}
