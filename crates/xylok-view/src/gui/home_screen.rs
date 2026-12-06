use iced::{Element, widget::text};

use crate::app::{App, Message};

pub fn home_screen(app: &App) -> Element<'static, Message> {
    text("Home screen!").into()
}
