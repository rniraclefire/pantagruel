# Contributing

## Style Guide

### Design

- RobloxCustom preferred for classes
- Phosphor Icons preferred for interface

### Imports

- Don't bother `pub use`-ing, autocomplete is plenty
- Usually refer to external crates by path: `egui::Path`
- `use` Prometheus's own members
- Group imports into one block

### Egui

- `impl Widget` for small leaf widgets like buttons
- `pub fn show(&mut Ui, FnOnce(&mut Ui))` for container widgets like toolbars
- `pub fn show(&mut Ui)` for widgets that own non-trivial state like the output
- Do not ever ever use magic numbers especially for spacing. Let the theme do the work.

### Misc

- [Don't Write Comments.](https://www.youtube.com/watch?v=Bf7vDBBOBUA) This
  extends to documentation, as 1. Prometheus is not consumed by other crates
  and 2. Prometheus will have it's own website
