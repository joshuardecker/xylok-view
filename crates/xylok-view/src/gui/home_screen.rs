use iced::{
    Border, Element, Fill, Theme,
    widget::{column, container, row, space, text},
};

use crate::{
    app::{App, Message},
    gui::{BIG_GAP, SMALL_RADIUS},
};

pub fn home_screen(app: &App) -> Element<'static, Message> {
    column![
        space().width(Fill).height(BIG_GAP + 40.0 + BIG_GAP),
        row![
            space().width(BIG_GAP).height(Fill),
            container(text("hello!"))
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
            space().width(BIG_GAP).height(Fill),
        ],
        space().width(Fill).height(BIG_GAP)
    ]
    .into()
}
