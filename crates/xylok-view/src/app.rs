use std::{collections::HashMap, fs::File, io::Read, rc::Rc, sync::Arc, time::Instant};

use iced::{
    Animation, Element, Size, Subscription, Task, Theme,
    theme::Custom,
    widget::{operation, stack},
    window::{self, icon},
};

#[cfg(target_os = "linux")]
use iced::window::settings::PlatformSpecific;
use rfd::AsyncFileDialog;

use crate::{
    benchmark::{Benchmark, Rule, xylok},
    gui,
    palette::DARK_PALETTE,
    window::{WindowData, WindowType},
};

#[derive(Debug, Clone)]
pub enum Message {
    WindowOpened {
        id: window::Id,
        window_data: WindowData,
    },
    WindowClosed(window::Id),
    WindowToggleMaximized(window::Id),
    WindowMinimize(window::Id),
    WindowMove(window::Id),
    WindowStretch(window::Id, window::Direction),
    WindowResizedByOutsider(window::Id),
    WindowCheckMaximized(window::Id, bool),

    NewAnimationFrame,

    OpenSettings,

    ToggleLeftSidebar,

    AddBenchmark(Option<Benchmark>),
    OpenBenchmark {
        index: usize,
    },
    CloseBenchmark {
        index: usize,
    },
    TriggerBenchmarkFilePick,
}

#[derive(Debug, Clone)]
pub struct App {
    pub windows: HashMap<window::Id, WindowData>,

    pub benchmarks: Vec<Rc<Benchmark>>,
    pub current_benchmark: Option<Rc<Benchmark>>,
    pub current_rule: Option<Rule>,

    pub show_left_sidebar: bool,

    pub animations: HashMap<String, Animation<f32>>,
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
                benchmarks: Vec::new(),
                current_benchmark: None,
                current_rule: None,
                show_left_sidebar: false,
                animations: HashMap::new(),
            },
            open.map(|id| Message::WindowOpened {
                id,
                window_data: WindowData::default(),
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
            Message::WindowMove(id) => window::drag(id),
            Message::WindowStretch(id, direction) => window::drag_resize(id, direction),
            Message::WindowResizedByOutsider(id) => window::is_maximized(id)
                .map(move |is_maximized| Message::WindowCheckMaximized(id, is_maximized)),
            Message::WindowCheckMaximized(id, is_maximized) => {
                let Some(window) = self.windows.get_mut(&id) else {
                    return Task::none();
                };

                window.is_maximized = is_maximized;

                Task::none()
            }

            Message::OpenSettings => {
                let (_, open) = window::open(window::Settings {
                    size: Size::new(750.0, 450.0),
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

                open.map(|id| Message::WindowOpened {
                    id,
                    window_data: WindowData {
                        title: "Settings".into(),
                        window_type: WindowType::Settings,
                        ..Default::default()
                    },
                })
            }

            Message::NewAnimationFrame => Task::none(),

            Message::ToggleLeftSidebar => {
                // Dont let the user toggle the sidebar if its animation is currently playing.
                if let Some(animation) = self.animations.get("ToggleLeftSidebar") {
                    if animation.is_animating(Instant::now()) {
                        return Task::none();
                    }
                }

                if self.show_left_sidebar {
                    let animation = Animation::new(1.0).quick().go(0.0, Instant::now());

                    self.animations
                        .insert("ToggleLeftSidebar".into(), animation);
                } else {
                    let animation = Animation::new(0.0).quick().go(1.0, Instant::now());

                    self.animations
                        .insert("ToggleLeftSidebar".into(), animation);
                }

                self.show_left_sidebar = !self.show_left_sidebar;

                Task::none()
            }

            Message::AddBenchmark(benchmark) => {
                let Some(benchmark) = benchmark else {
                    return Task::none();
                };

                log::info!("successfully loaded new benchmark");

                self.benchmarks.push(Rc::new(benchmark));

                Task::done(Message::OpenBenchmark {
                    index: self.benchmarks.len() - 1,
                })
            }
            Message::OpenBenchmark { index } => {
                let Some(benchmark) = self.benchmarks.get(index) else {
                    return Task::none();
                };

                self.current_benchmark = Some(benchmark.to_owned());

                if let Some((_, rule)) = benchmark.rules.first_key_value() {
                    self.current_rule = Some(rule.to_owned());
                }

                Task::none()
            }
            Message::CloseBenchmark { index } => {
                if index >= self.benchmarks.len() {
                    return Task::none();
                }

                let removed_benchmark = self.benchmarks.remove(index);

                // If there is no current benchmark, we are done here.
                let Some(benchmark) = &self.current_benchmark else {
                    return Task::none();
                };

                // If the currently selected benchmark is not the one just removed,
                // we are done here.
                if removed_benchmark.title != benchmark.title {
                    return Task::none();
                }

                // At this point, it is known we need to remove the current benchmark.

                if self.benchmarks.is_empty() {
                    self.current_benchmark = None;

                    return Task::none();
                }

                if index >= self.benchmarks.len() {
                    let index = index - 1;
                    self.current_benchmark = Some(self.benchmarks[index].clone());
                }

                Task::none()
            }
            Message::TriggerBenchmarkFilePick => {
                Task::perform(benchmark_file_pick(), Message::AddBenchmark)
            }
        }
    }

    pub fn view(&self, window_id: window::Id) -> Element<'_, Message> {
        let window_decorations = gui::window_decorations(&self, window_id);
        let content = gui::content(&self);

        stack!(window_decorations, content).into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions =
            vec![window::resize_events().map(|(id, _size)| Message::WindowResizedByOutsider(id))];

        if self
            .animations
            .values()
            .any(|animation| animation.is_animating(Instant::now()))
        {
            subscriptions.push(window::frames().map(|_| Message::NewAnimationFrame));
        }

        Subscription::batch(subscriptions)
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

/// Open the file picker, allowing a user to select a benchmark file to load
/// into the app. If it fails, an error is logged.
async fn benchmark_file_pick() -> Option<Benchmark> {
    let home_dir = dirs::home_dir()?;

    let Some(file_handle) = AsyncFileDialog::new()
        .add_filter("STIG", &["toml", "xml", "zip", "ckl", "cklb"])
        .set_directory(home_dir)
        .set_title("Xylok View - Select a File")
        .pick_file()
        .await
    else {
        log::info!("user closed file picking window");
        return None;
    };

    let mut buffer = Vec::new();
    let mut file = File::open(file_handle.path()).ok()?;
    file.read_to_end(&mut buffer).ok()?;

    let benchmark = match file_handle.path().extension().map(|os_str| os_str.to_str()) {
        Some(Some("toml")) => xylok::load_xylok(&buffer).ok(),
        _ => None,
    };

    if benchmark.is_none() {
        log::error!("failed to load a new benchmark");
    }

    benchmark
}
