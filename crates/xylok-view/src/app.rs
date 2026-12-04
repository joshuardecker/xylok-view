use std::{collections::HashMap, sync::Arc};

use iced::{
    Element, Subscription, Task, Theme,
    theme::Custom,
    widget::operation,
    window::{self, icon},
};

#[cfg(target_os = "linux")]
use iced::window::settings::PlatformSpecific;

use crate::{gui, palette::DARK_PALETTE, window::WindowData};

#[derive(Debug, Clone)]
pub enum Message {
    WindowOpened {
        id: window::Id,
        window_data: WindowData,
    },
    WindowClosed(window::Id),
    WindowToggleMaximized(window::Id),
    WindowMinimize(window::Id),
}

#[derive(Debug, Clone)]
pub struct App {
    windows: HashMap<window::Id, WindowData>,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let (_, open) = window::open(window::Settings {
            maximized: false,
            decorations: false,
            icon: Some(
                icon::from_file_data(include_bytes!("../assets/logo-128.png"), None)
                    .expect("could not load app icon"),
            ),

            #[cfg(target_os = "linux")]
            platform_specific: PlatformSpecific {
                application_id: "io.github.joshuardecker.xylok-view".into(),
                override_redirect: false,
            },

            ..Default::default()
        });

        (
            App {
                windows: HashMap::new(),
            },
            open.map(|id| Message::WindowOpened {
                id,
                window_data: WindowData {
                    main: true,
                    ..Default::default()
                },
            }),
        )
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowOpened { id, window_data } => {
                self.windows.insert(id, window_data);

                let focus_window = operation::focus(format!("input-{id}"));
                focus_window
            }
            Message::WindowClosed(id) => {
                self.windows.remove(&id);

                if self.windows.len() != 0 {
                    window::close(id)
                } else {
                    iced::exit()
                }
            }
            Message::WindowToggleMaximized(id) => {
                let Some(window) = self.windows.get_mut(&id) else {
                    return Task::none();
                };

                window.is_maximized = !window.is_maximized;

                window::toggle_maximize(id)
            }
            Message::WindowMinimize(id) => {
                // Dont change the state of the window in self.windows.
                // That only tracks if the window has been toggled maximized,
                // not if the user can see it or not.

                window::minimize(id, true)
            }
        }
    }

    pub fn view(&self, window_id: window::Id) -> Element<'_, Message> {
        let window = self.windows.get(&window_id).cloned().unwrap_or_default();

        gui::window_decorations::window_decorations(window_id, window)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::none()
    }

    pub fn title(&self, window_id: window::Id) -> String {
        if let Some(window) = self.windows.get(&window_id) {
            window.title.clone()
        } else {
            // If the window id cannot be found for some reason,
            // just default to the name of the application.
            "Xylok View".into()
        }
    }

    pub fn theme(&self, _window_id: window::Id) -> Theme {
        Theme::Custom(Arc::new(Custom::new("Custom Dark".into(), DARK_PALETTE)))
    }
}
