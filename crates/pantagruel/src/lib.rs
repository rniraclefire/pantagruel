use pantagruel_browser::Browser;

pub enum Screen {
    Browser(Browser),
}

pub struct App {
    screen: Screen,
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);

        Self {
            screen: Screen::Browser(Browser::default()),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        match &mut self.screen {
            Screen::Browser(browser) => browser.show(ctx),
        }
    }
}
