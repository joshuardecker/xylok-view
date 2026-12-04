use iced::mouse::Interaction;
use iced::widget::{button, column, container, mouse_area, opaque, row, space, stack, svg, text};
use iced::{Border, Color, Element, Fill, Theme, border, window};

use crate::app::Message;
use crate::gui::{BIG_GAP, RADIUS, SMALL_GAP, VERY_BIG_GAP};
use crate::window::{WindowData, WindowType};

pub fn window_decorations(window_id: window::Id, window: WindowData) -> Element<'static, Message> {
    let drag_regions: Element<'_, Message> = container(column![
        row![
            mouse_area(space().width(VERY_BIG_GAP).height(BIG_GAP))
                .interaction(Interaction::ResizingDiagonallyDown)
                .on_press(Message::WindowStretch(
                    window_id,
                    window::Direction::NorthWest
                )),
            mouse_area(space().width(Fill).height(BIG_GAP))
                .interaction(Interaction::ResizingVertically)
                .on_press(Message::WindowStretch(window_id, window::Direction::North)),
            mouse_area(space().width(VERY_BIG_GAP).height(BIG_GAP))
                .interaction(Interaction::ResizingDiagonallyUp)
                .on_press(Message::WindowStretch(
                    window_id,
                    window::Direction::NorthEast
                )),
        ],
        row![
            mouse_area(space().width(BIG_GAP).height(VERY_BIG_GAP))
                .interaction(Interaction::ResizingDiagonallyDown)
                .on_press(Message::WindowStretch(
                    window_id,
                    window::Direction::NorthWest
                )),
            space::horizontal(),
            mouse_area(space().width(BIG_GAP).height(VERY_BIG_GAP))
                .interaction(Interaction::ResizingDiagonallyUp)
                .on_press(Message::WindowStretch(
                    window_id,
                    window::Direction::NorthEast
                )),
        ],
        row![
            mouse_area(space().width(BIG_GAP).height(Fill))
                .interaction(Interaction::ResizingHorizontally)
                .on_press(Message::WindowStretch(window_id, window::Direction::West)),
            space::horizontal(),
            mouse_area(space().width(BIG_GAP).height(Fill))
                .interaction(Interaction::ResizingHorizontally)
                .on_press(Message::WindowStretch(window_id, window::Direction::East)),
        ],
        row![
            mouse_area(space().width(BIG_GAP).height(VERY_BIG_GAP))
                .interaction(Interaction::ResizingDiagonallyUp)
                .on_press(Message::WindowStretch(
                    window_id,
                    window::Direction::SouthWest
                )),
            space::horizontal(),
            mouse_area(space().width(BIG_GAP).height(VERY_BIG_GAP))
                .interaction(Interaction::ResizingDiagonallyDown)
                .on_press(Message::WindowStretch(
                    window_id,
                    window::Direction::SouthEast
                )),
        ],
        row![
            mouse_area(space().width(VERY_BIG_GAP).height(BIG_GAP))
                .interaction(Interaction::ResizingDiagonallyUp)
                .on_press(Message::WindowStretch(
                    window_id,
                    window::Direction::SouthWest
                )),
            mouse_area(space().width(Fill).height(BIG_GAP))
                .interaction(Interaction::ResizingVertically)
                .on_press(Message::WindowStretch(window_id, window::Direction::South)),
            mouse_area(space().width(VERY_BIG_GAP).height(BIG_GAP))
                .interaction(Interaction::ResizingDiagonallyDown)
                .on_press(Message::WindowStretch(
                    window_id,
                    window::Direction::SouthEast
                )),
        ],
    ])
    .width(Fill)
    .height(Fill)
    .into();

    let move_region: Element<'_, Message> = container(
        mouse_area(space().width(Fill).height(VERY_BIG_GAP * 2.0)) // Even bigger!
            .interaction(Interaction::Grab)
            .on_press(Message::WindowMove(window_id)),
    )
    .width(Fill)
    .padding(BIG_GAP)
    .into();

    // Only add the menu buttons on the main window.
    let menu_buttons: Element<'_, Message> = if window.window_type == WindowType::Main {
        row![
            button(text("File")).padding(SMALL_GAP).style(
                |theme: &Theme, status: button::Status| {
                    let palette = theme.extended_palette();

                    match status {
                        button::Status::Active | button::Status::Disabled => button::Style {
                            background: Some(Color::TRANSPARENT.into()),
                            text_color: palette.primary.base.color,
                            ..Default::default()
                        },
                        button::Status::Hovered | button::Status::Pressed => button::Style {
                            background: Some(palette.background.weaker.color.into()),
                            text_color: palette.background.weaker.text,
                            border: border::rounded(RADIUS),
                            ..Default::default()
                        },
                    }
                }
            ),
            space().width(VERY_BIG_GAP),
            button(text("View")).padding(SMALL_GAP).style(
                |theme: &Theme, status: button::Status| {
                    let palette = theme.extended_palette();

                    match status {
                        button::Status::Active | button::Status::Disabled => button::Style {
                            background: Some(Color::TRANSPARENT.into()),
                            text_color: palette.primary.base.color,
                            ..Default::default()
                        },
                        button::Status::Hovered | button::Status::Pressed => button::Style {
                            background: Some(palette.background.weaker.color.into()),
                            text_color: palette.background.weaker.text,
                            border: border::rounded(RADIUS),
                            ..Default::default()
                        },
                    }
                }
            ),
            space().width(VERY_BIG_GAP),
            button(text("Settings"))
                .padding(SMALL_GAP)
                .style(|theme: &Theme, status: button::Status| {
                    let palette = theme.extended_palette();

                    match status {
                        button::Status::Active | button::Status::Disabled => button::Style {
                            background: Some(Color::TRANSPARENT.into()),
                            text_color: palette.primary.base.color,
                            ..Default::default()
                        },
                        button::Status::Hovered | button::Status::Pressed => button::Style {
                            background: Some(palette.background.weaker.color.into()),
                            text_color: palette.background.weaker.text,
                            border: border::rounded(RADIUS),
                            ..Default::default()
                        },
                    }
                })
                .on_press(Message::OpenSettings)
        ]
        .into()
    } else {
        space().into()
    };

    let title: Element<'_, Message> = container(row![
        space::horizontal(),
        text(window.title),
        space::horizontal(),
    ])
    .width(Fill)
    .padding(VERY_BIG_GAP)
    .into();

    let resize_svg = if window.is_maximized {
        svg(svg::Handle::from_memory(include_bytes!(
            "../../assets/gui/compress.svg"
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
    } else {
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
    };

    let decorations: Element<'_, Message> = container(row![
        menu_buttons,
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
            button(resize_svg)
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
    .height(Fill)
    .padding(VERY_BIG_GAP)
    .style(|_theme: &Theme| {
        container::Style {
            background: Some(Color::TRANSPARENT.into()),
            // Adds a colored border to the application, making it easier
            // to differentiate multiple windows on top of each other.
            border: Border {
                color: Color::BLACK,
                width: SMALL_GAP,
                ..Default::default()
            },
            ..Default::default()
        }
    })
    .into();

    stack!(drag_regions, move_region, title, decorations).into()
}
