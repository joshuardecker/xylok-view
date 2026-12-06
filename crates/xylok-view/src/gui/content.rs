use std::time::Instant;

use iced::{
    Border, Center, Element, Fill, Theme,
    widget::{column, container, row, space, text},
};

use crate::{
    app::{App, Message},
    gui::{
        BIG_GAP, SMALL_RADIUS, VERY_BIG_GAP, benchmark_view::benchmark_view,
        home_screen::home_screen,
    },
};

pub fn content(app: &App) -> Element<'static, Message> {
    let actual_content = actual_content(app);

    column![
        space().width(Fill).height(BIG_GAP + 40.0 + BIG_GAP),
        row![
            space().width(BIG_GAP).height(Fill),
            actual_content,
            space().width(BIG_GAP).height(Fill),
        ],
        space().width(Fill).height(BIG_GAP)
    ]
    .into()
}

fn actual_content(app: &App) -> Element<'static, Message> {
    let left_sidebar_width_modifier = app
        .animations
        .get("ToggleLeftSidebar")
        .map(|animation| animation.interpolate_with(|t| t, Instant::now()))
        .unwrap_or(0.0);

    // Cut off content from rendering when the sidebar has a very small width.
    // Prevents text from clipping and looking bad.
    let left_sidebar: Element<'_, Message> = if left_sidebar_width_modifier > 0.1 {
        row![
            container(text("Sidebar!"))
                .width(400.0 * left_sidebar_width_modifier)
                .height(Fill)
                .align_x(Center)
                .align_y(Center)
                .style(|theme: &Theme| {
                    let palette = theme.extended_palette();

                    container::Style {
                        text_color: Some(palette.background.weakest.text),
                        background: Some(palette.background.weakest.color.into()),
                        border: Border {
                            radius: SMALL_RADIUS.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                }),
            space().width(VERY_BIG_GAP * left_sidebar_width_modifier)
        ]
        .into()
    } else {
        space().into()
    };

    let displayed_content: Element<'_, Message> = if app.current_benchmark.is_some() {
        benchmark_view(app)
    } else {
        home_screen(app)
    };

    row![
        left_sidebar,
        container(displayed_content)
            .center(Fill)
            .style(|theme: &Theme| {
                let palette = theme.extended_palette();

                container::Style {
                    text_color: Some(palette.background.weakest.text),
                    background: Some(palette.background.weakest.color.into()),
                    border: Border {
                        radius: SMALL_RADIUS.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }),
    ]
    .into()
}
