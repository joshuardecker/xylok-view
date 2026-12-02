use iced::{Element, Task, widget::text};

#[derive(Debug, Clone)]
pub enum Message {}

#[derive(Debug, Clone)]
pub struct App {}

impl App {
    pub fn new() -> Self {
        App {}
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        text("Hello!").into()
    }
}
