use env_logger::Env;
use iced::Font;

mod app;
mod benchmark;
mod gui;
mod palette;
mod widgets;
mod window;

fn main() -> iced::Result {
    // Make sure log::info actually logs.
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    use app::App;

    iced::daemon(App::new, App::update, App::view)
        .font(include_bytes!(
            "../assets/OpenSans-VariableFont_wdth,wght.ttf"
        ))
        .default_font(Font::with_name("Open Sans"))
        .title(App::title)
        .subscription(App::subscription)
        .theme(App::theme)
        .run()
}
