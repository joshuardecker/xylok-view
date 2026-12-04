#[derive(Debug, Clone)]
pub struct WindowData {
    pub title: String,
    pub is_maximized: bool,
    pub main: bool,
}

impl Default for WindowData {
    fn default() -> Self {
        WindowData {
            title: "Xylok View".into(),
            is_maximized: false,
            main: false,
        }
    }
}
