use iced::{Element, widget::text};

use crate::app::{App, Message};

pub fn benchmark_view(app: &App) -> Element<'static, Message> {
    text("Benchmark view!").into()
}
