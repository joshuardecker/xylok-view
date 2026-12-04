use iced::Length::Fill;
use iced::widget::{button, container, opaque, row, space, svg, text};
use iced::{Color, Element, Theme, border, window};

use crate::app::Message;
use crate::gui::{RADIUS, SMALL_GAP, VERY_BIG_GAP};
use crate::window::WindowData;

pub fn window_decorations(window_id: window::Id, window: WindowData) -> Element<'static, Message> {
    container(row![
        space::horizontal(),
        text(window.title).center(),
        space::horizontal(),
        opaque(
            button(
                svg(svg::Handle::from_memory(include_bytes!(
                    "../../assets/gui/down.svg"
                )))
                .width(20)
                .height(20)
                .style(|theme: &Theme, status: svg::Status| {
                    let palette = theme.extended_palette();

                    match status {
                        svg::Status::Idle => svg::Style {
                            color: Some(palette.primary.base.color),
                        },
                        svg::Status::Hovered => svg::Style {
                            color: Some(palette.background.base.text),
                        },
                    }
                })
            )
            .padding(SMALL_GAP)
            .style(|theme: &Theme, status: button::Status| {
                let palette = theme.extended_palette();

                match status {
                    button::Status::Active | button::Status::Disabled => button::Style {
                        background: Some(Color::TRANSPARENT.into()),
                        ..Default::default()
                    },
                    button::Status::Hovered | button::Status::Pressed => button::Style {
                        background: Some(palette.background.weaker.color.into()),
                        border: border::rounded(RADIUS),
                        ..Default::default()
                    },
                }
            })
            .on_press(Message::WindowMinimize(window_id))
        ),
        space().width(VERY_BIG_GAP),
        opaque(
            button(
                svg(svg::Handle::from_memory(include_bytes!(
                    "../../assets/gui/expand.svg"
                )))
                .width(20)
                .height(20)
                .style(|theme: &Theme, status: svg::Status| {
                    let palette = theme.extended_palette();

                    match status {
                        svg::Status::Idle => svg::Style {
                            color: Some(palette.primary.base.color),
                        },
                        svg::Status::Hovered => svg::Style {
                            color: Some(palette.background.base.text),
                        },
                    }
                })
            )
            .padding(SMALL_GAP)
            .style(|theme: &Theme, status: button::Status| {
                let palette = theme.extended_palette();

                match status {
                    button::Status::Active | button::Status::Disabled => button::Style {
                        background: Some(Color::TRANSPARENT.into()),
                        ..Default::default()
                    },
                    button::Status::Hovered | button::Status::Pressed => button::Style {
                        background: Some(palette.background.weaker.color.into()),
                        border: border::rounded(RADIUS),
                        ..Default::default()
                    },
                }
            })
            .on_press(Message::WindowToggleMaximized(window_id))
        ),
        space().width(VERY_BIG_GAP),
        opaque(
            button(
                svg(svg::Handle::from_memory(include_bytes!(
                    "../../assets/gui/x.svg"
                )))
                .width(20)
                .height(20)
                .style(|theme: &Theme, status: svg::Status| {
                    let palette = theme.extended_palette();

                    match status {
                        svg::Status::Idle => svg::Style {
                            color: Some(palette.primary.base.color),
                        },
                        svg::Status::Hovered => svg::Style {
                            color: Some(palette.background.base.text),
                        },
                    }
                })
            )
            .padding(SMALL_GAP)
            .style(|theme: &Theme, status: button::Status| {
                let palette = theme.extended_palette();

                match status {
                    button::Status::Active | button::Status::Disabled => button::Style {
                        background: Some(Color::TRANSPARENT.into()),
                        ..Default::default()
                    },
                    button::Status::Hovered | button::Status::Pressed => button::Style {
                        background: Some(palette.background.weaker.color.into()),
                        border: border::rounded(RADIUS),
                        ..Default::default()
                    },
                }
            })
            .on_press(Message::WindowClosed(window_id))
        ),
    ])
    .width(Fill)
    .padding(VERY_BIG_GAP)
    .style(|_: &Theme| container::Style {
        background: Some(Color::TRANSPARENT.into()),
        ..Default::default()
    })
    .into()
}
