mod app;
mod components;
mod domain;

use dioxus::desktop::{Config, LogicalSize, WindowBuilder};

fn main() {
    let config = Config::new().with_menu(None).with_window(
        WindowBuilder::new()
            .with_title("Organizador de arquivos")
            .with_inner_size(LogicalSize::new(800.0, 450.0))
            .with_resizable(false),
    );

    dioxus::LaunchBuilder::desktop()
        .with_cfg(config)
        .launch(app::App);
}
