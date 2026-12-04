use atelier::App;

fn main() -> anyhow::Result<()> {
    eframe::run_native(
        "Atelier",
        eframe::NativeOptions {
            ..Default::default()
        },
        Box::new(move |cc| Ok(Box::new(App::new(&cc)))),
    )
    .map_err(anyhow::Error::msg)
}
