#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowType {
    Main,
    Settings,
}

#[derive(Debug, Clone)]
pub struct WindowData {
    pub title: String,
    pub is_maximized: bool,
    pub window_type: WindowType,
}

impl Default for WindowData {
    fn default() -> Self {
        WindowData {
            title: "Xylok View".into(),
            is_maximized: false,
            window_type: WindowType::Main,
        }
    }
}
