use iced::{Element, Length, Padding, Pixels, advanced::renderer, widget};

pub struct HoverMenu<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    id: Option<widget::Id>,
    spacing: f32,
    padding: Padding,
    width: Length,
    height: Length,
    max_width: f32,
    max_height: f32,
    clip: bool,
    content: Element<'a, Message, Theme, Renderer>, // The content the user hovers their mouse over.
    menu_content: Vec<Element<'a, Message, Theme, Renderer>>, // The menu that is revealed.
}

impl<'a, Message, Theme, Renderer> HoverMenu<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self::from_vec(content, Vec::new())
    }

    pub fn from_vec(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        menu_content: Vec<Element<'a, Message, Theme, Renderer>>,
    ) -> Self {
        let content = content.into();

        Self {
            id: None,
            spacing: 0.0,
            padding: Padding::ZERO,
            width: Length::Shrink,
            height: Length::Shrink,
            max_width: f32::INFINITY,
            max_height: f32::INFINITY,
            clip: false,
            content,
            menu_content,
        }
    }

    pub fn with_capacity(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        capacity: usize,
    ) -> Self {
        Self::from_vec(content, Vec::with_capacity(capacity))
    }

    pub fn with_menu_content(
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        menu_content: impl IntoIterator<Item = Element<'a, Message, Theme, Renderer>>,
    ) -> Self {
        let iterator = menu_content.into_iter();

        Self::with_capacity(content, iterator.size_hint().0).extend(iterator)
    }

    pub fn id(mut self, id: widget::Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn spacing(mut self, amount: impl Into<Pixels>) -> Self {
        self.spacing = amount.into().0;
        self
    }

    pub fn padding<P: Into<Padding>>(mut self, padding: P) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = max_width.into().0;
        self
    }

    pub fn max_height(mut self, max_height: impl Into<Pixels>) -> Self {
        self.max_height = max_height.into().0;
        self
    }

    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    pub fn push(mut self, child: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        let child = child.into();
        let child_size = child.as_widget().size_hint();

        if !child_size.is_void() {
            self.width.enclose(child_size.width);
            self.height.enclose(child_size.height);
            self.menu_content.push(child);
        }

        self
    }

    pub fn extend(
        self,
        menu_content: impl IntoIterator<Item = Element<'a, Message, Theme, Renderer>>,
    ) -> Self {
        menu_content.into_iter().fold(self, Self::push)
    }
}

pub fn hover_menu<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> HoverMenu<'a, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    HoverMenu::new(content)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Shown,
    Hidden,
}
