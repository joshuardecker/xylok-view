use iced::{
    Font,
    window::{Settings, icon},
};

mod app;

fn main() -> iced::Result {
    use app::App;

    iced::application(App::new, App::update, App::view)
        .window(Settings {
            decorations: false,
            icon: Some(
                icon::from_file_data(include_bytes!("../assets/logo-128.png"), None)
                    .expect("could not load app icon"),
            ),
            ..Default::default()
        })
        .title("Xylok View")
        .font(include_bytes!(
            "../assets/OpenSans-VariableFont_wdth,wght.ttf"
        ))
        .default_font(Font::with_name("Open Sans"))
        .run()
}
