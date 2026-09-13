use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    mem,
    sync::Arc,
};

use iced::{
    Color, Element, Padding, Pixels, Theme,
    advanced::text::Highlight,
    border, color,
    font::{self, Font},
    padding,
    theme::palette,
    widget::{span, text},
};
use iced_graphics::text::Paragraph as ConcreteP;

use crate::widgets::selectable_rich_text::SelectableRichText;

/// A Markdown item.
#[derive(Debug, Clone)]
pub enum Item<Message> {
    /// A heading.
    Heading(pulldown_cmark::HeadingLevel, Text<Message>),
    /// A paragraph.
    Paragraph(Text<Message>),
    /// A code block.
    CodeBlock(String),
    /// A list.
    List {
        /// The first number of the list, if it is ordered.
        start: Option<u64>,
        /// The items of the list.
        bullets: Vec<Bullet<Message>>,
    },
    /// A horizontal separator.
    Rule,
}

/// A bunch of parsed Markdown text.
#[derive(Debug, Clone)]
pub struct Text<Message> {
    spans: Vec<Span>,
    last_style: Cell<Option<Style>>,
    last_styled_spans: RefCell<Arc<[text::Span<'static, Message>]>>,
}

#[derive(Debug, Clone)]
pub enum Span {
    Standard {
        text: String,
        strikethrough: bool,
        strong: bool,
        emphasis: bool,
        code: bool,
    },
}

/// The item of a list.
#[derive(Debug, Clone)]
pub struct Bullet<Message> {
    pub items: Vec<Item<Message>>,
}

/// Configuration controlling Markdown rendering in [`view`].
#[derive(Debug, Clone, Copy)]
pub struct Settings {
    /// The base text size.
    pub text_size: Pixels,
    /// The text size of level 1 heading.
    pub h1_size: Pixels,
    /// The text size of level 2 heading.
    pub h2_size: Pixels,
    /// The text size of level 3 heading.
    pub h3_size: Pixels,
    /// The text size of level 4 heading.
    pub h4_size: Pixels,
    /// The text size of level 5 heading.
    pub h5_size: Pixels,
    /// The text size of level 6 heading.
    pub h6_size: Pixels,
    /// The styling of the Markdown.
    pub style: Style,
}

/// The text styling of some Markdown rendering in [`view`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    /// The [`Font`] to be applied to basic text.
    pub font: Font,
    /// The [`Highlight`] to be applied to the background of inline code.
    pub inline_code_highlight: Highlight,
    /// The [`Padding`] to be applied to the background of inline code.
    pub inline_code_padding: Padding,
    /// The [`Color`] to be applied to inline code.
    pub inline_code_color: Color,
    /// The [`Font`] to be applied to inline code.
    pub inline_code_font: Font,
    /// The [`Font`] to be applied to code blocks.
    pub code_block_font: Font,
}

impl<Message> Text<Message> {
    fn new(spans: Vec<Span>) -> Self {
        Self {
            spans,
            last_style: Cell::default(),
            last_styled_spans: RefCell::default(),
        }
    }

    /// Returns the [`rich_text()`] spans ready to be used for the given style.
    ///
    /// This method performs caching for you. It will only reallocate if the [`Style`]
    /// provided changes.
    pub fn spans(&self, style: Style) -> Arc<[text::Span<'static, Message>]> {
        if Some(style) != self.last_style.get() {
            *self.last_styled_spans.borrow_mut() = self
                .spans
                .iter()
                .map(|span| span.view::<Message>(&style))
                .collect();

            self.last_style.set(Some(style));
        }

        self.last_styled_spans.borrow().clone()
    }
}

impl Span {
    fn view<Message>(&self, style: &Style) -> text::Span<'static, Message> {
        match self {
            Span::Standard {
                text,
                strikethrough,
                strong,
                emphasis,
                code,
            } => {
                let span = span(text.clone()).strikethrough(*strikethrough);

                if *code {
                    span.font(style.inline_code_font)
                        .color(style.inline_code_color)
                        .background(style.inline_code_highlight.background)
                        .border(style.inline_code_highlight.border)
                        .padding(style.inline_code_padding)
                } else if *strong || *emphasis {
                    span.font(Font {
                        weight: if *strong {
                            font::Weight::Bold
                        } else {
                            font::Weight::Normal
                        },
                        style: if *emphasis {
                            font::Style::Italic
                        } else {
                            font::Style::Normal
                        },
                        ..style.font
                    })
                } else {
                    span.font(style.font)
                }
            }
        }
    }
}

impl<Message> Bullet<Message> {
    fn items(&self) -> &[Item<Message>] {
        &self.items
    }

    fn push(&mut self, item: Item<Message>) {
        self.items.push(item);
    }
}

pub fn parse<Message>(markdown: &str) -> impl Iterator<Item = Item<Message>> + '_
where
    Message: 'static,
{
    parse_with(markdown)
}

fn parse_with<Message>(markdown: &str) -> impl Iterator<Item = Item<Message>> + '_
where
    Message: 'static,
{
    enum Scope<Message> {
        List(List<Message>),
    }

    struct List<Message> {
        start: Option<u64>,
        bullets: Vec<Bullet<Message>>,
    }

    let mut spans = Vec::new();

    let mut code = String::new();

    let mut strong = false;

    let mut emphasis = false;

    let mut strikethrough = false;

    let mut metadata = false;

    let mut code_block = false;

    let mut stack = Vec::new();

    let parser = pulldown_cmark::Parser::new_ext(
        markdown,
        pulldown_cmark::Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
            | pulldown_cmark::Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS
            | pulldown_cmark::Options::ENABLE_STRIKETHROUGH,
    );

    let produce = move |stack: &mut Vec<Scope<Message>>, item: Item<Message>| {
        if let Some(scope) = stack.last_mut() {
            match scope {
                Scope::List(list) => {
                    list.bullets.last_mut()?.push(item);
                }
            }
            None
        } else {
            Some(item)
        }
    };

    let parser = parser.into_offset_iter();

    // We want to keep the `spans` capacity
    #[allow(clippy::drain_collect)]
    parser.filter_map(move |(event, _source)| match event {
        pulldown_cmark::Event::Start(tag) => match tag {
            pulldown_cmark::Tag::Strong if !metadata => {
                strong = true;
                None
            }
            pulldown_cmark::Tag::Emphasis if !metadata => {
                emphasis = true;
                None
            }
            pulldown_cmark::Tag::Strikethrough if !metadata => {
                strikethrough = true;
                None
            }
            pulldown_cmark::Tag::List(first_item) if !metadata => {
                let prev = if spans.is_empty() {
                    None
                } else {
                    produce(
                        &mut stack,
                        Item::Paragraph(Text::new(spans.drain(..).collect())),
                    )
                };

                stack.push(Scope::List(List {
                    start: first_item,
                    bullets: Vec::new(),
                }));

                prev
            }
            pulldown_cmark::Tag::Item => {
                if let Some(Scope::List(list)) = stack.last_mut() {
                    list.bullets.push(Bullet { items: Vec::new() });
                }

                None
            }
            pulldown_cmark::Tag::CodeBlock(_) if !metadata => {
                code_block = true;

                if spans.is_empty() {
                    None
                } else {
                    produce(
                        &mut stack,
                        Item::Paragraph(Text::new(spans.drain(..).collect())),
                    )
                }
            }
            pulldown_cmark::Tag::MetadataBlock(_) => {
                metadata = true;
                None
            }
            _ => None,
        },
        pulldown_cmark::Event::End(tag) => match tag {
            pulldown_cmark::TagEnd::Heading(level) if !metadata => produce(
                &mut stack,
                Item::Heading(level, Text::new(spans.drain(..).collect())),
            ),
            pulldown_cmark::TagEnd::Strong if !metadata => {
                strong = false;
                None
            }
            pulldown_cmark::TagEnd::Emphasis if !metadata => {
                emphasis = false;
                None
            }
            pulldown_cmark::TagEnd::Strikethrough if !metadata => {
                strikethrough = false;
                None
            }
            pulldown_cmark::TagEnd::Paragraph if !metadata => {
                if spans.is_empty() {
                    None
                } else {
                    produce(
                        &mut stack,
                        Item::Paragraph(Text::new(spans.drain(..).collect())),
                    )
                }
            }
            pulldown_cmark::TagEnd::Item if !metadata => {
                if spans.is_empty() {
                    None
                } else {
                    produce(
                        &mut stack,
                        Item::Paragraph(Text::new(spans.drain(..).collect())),
                    )
                }
            }
            pulldown_cmark::TagEnd::List(_) if !metadata => {
                let Scope::List(list) = stack.pop()?;

                produce(
                    &mut stack,
                    Item::List {
                        start: list.start,
                        bullets: list.bullets,
                    },
                )
            }
            pulldown_cmark::TagEnd::CodeBlock if !metadata => {
                code_block = false;
                produce(&mut stack, Item::CodeBlock(mem::take(&mut code)))
            }
            pulldown_cmark::TagEnd::MetadataBlock(_) => {
                metadata = false;
                None
            }
            _ => None,
        },
        pulldown_cmark::Event::Text(text) if !metadata => {
            if code_block {
                code.push_str(&text);
                return None;
            }

            let span = Span::Standard {
                text: text.into_string(),
                strong,
                emphasis,
                strikethrough,
                code: false,
            };

            spans.push(span);

            None
        }
        pulldown_cmark::Event::Code(code) if !metadata => {
            let span = Span::Standard {
                text: code.into_string(),
                strong,
                emphasis,
                strikethrough,
                code: true,
            };

            spans.push(span);
            None
        }
        pulldown_cmark::Event::SoftBreak if !metadata => {
            spans.push(Span::Standard {
                text: String::from("\n"),
                strikethrough,
                strong,
                emphasis,
                code: false,
            });
            None
        }
        pulldown_cmark::Event::HardBreak if !metadata => {
            spans.push(Span::Standard {
                text: String::from("\n"),
                strikethrough,
                strong,
                emphasis,
                code: false,
            });
            None
        }
        pulldown_cmark::Event::Rule => produce(&mut stack, Item::Rule),
        _ => None,
    })
}

impl Settings {
    /// Creates new [`Settings`] with default text size and the given [`Style`].
    pub fn with_style(style: impl Into<Style>) -> Self {
        Self::with_text_size(16, style)
    }

    /// Creates new [`Settings`] with the given base text size in [`Pixels`].
    ///
    /// Heading levels will be adjusted automatically. Specifically,
    /// the first level will be twice the base size, and then every level
    /// after that will be 25% smaller.
    pub fn with_text_size(text_size: impl Into<Pixels>, style: impl Into<Style>) -> Self {
        let text_size = text_size.into();

        Self {
            text_size,
            h1_size: text_size * 2.0,
            h2_size: text_size * 1.75,
            h3_size: text_size * 1.5,
            h4_size: text_size * 1.25,
            h5_size: text_size,
            h6_size: text_size,
            style: style.into(),
        }
    }
}

impl From<&Theme> for Settings {
    fn from(theme: &Theme) -> Self {
        Self::with_style(Style::from(theme))
    }
}

impl From<Theme> for Settings {
    fn from(theme: Theme) -> Self {
        Self::with_style(Style::from(theme))
    }
}

impl Style {
    /// Creates a new [`Style`] from the given [`palette::Palette`].
    pub fn from_palette(_palette: palette::Palette) -> Self {
        Self {
            font: Font::default(),
            inline_code_padding: padding::left(1).right(1),
            inline_code_highlight: Highlight {
                background: color!(0x111111).into(),
                border: border::rounded(4),
            },
            inline_code_color: Color::WHITE,
            inline_code_font: Font::MONOSPACE,
            code_block_font: Font::MONOSPACE,
        }
    }
}

impl From<palette::Palette> for Style {
    fn from(palette: palette::Palette) -> Self {
        Self::from_palette(palette)
    }
}

impl From<&Theme> for Style {
    fn from(theme: &Theme) -> Self {
        Self::from_palette(theme.palette())
    }
}

impl From<Theme> for Style {
    fn from(theme: Theme) -> Self {
        Self::from_palette(theme.palette())
    }
}

// ─────────────────────────────── Selectable Markdown ───────────────────────────────

/// A markdown view builder that supports text selection and pattern highlighting.
///
/// Created via [`view_selectable`]. Call [`highlight_str`](SelectableMarkdown::highlight_str)
/// to highlight a search pattern, then convert to [`Element`] via `Into`.
pub struct SelectableMarkdown<Message, Renderer> {
    items: Vec<Item<Message>>,
    settings: Settings,
    highlights: Vec<(String, Arc<dyn Fn(&Theme) -> Color>)>,
    _message: std::marker::PhantomData<Message>,
    _renderer: std::marker::PhantomData<Renderer>,
}

/// Display markdown items in a selectable, copyable view.
///
/// Text in paragraphs and headings can be selected with the mouse and copied
/// with Ctrl+C / Cmd+C. Use [`SelectableMarkdown::highlight_str`] to also
/// highlight search patterns before converting to [`Element`].
pub fn view_selectable<Message, Renderer>(
    items: impl IntoIterator<Item = Item<Message>>,
    settings: impl Into<Settings>,
) -> SelectableMarkdown<Message, Renderer>
where
    Renderer: iced::advanced::text::Renderer<Paragraph = ConcreteP, Font = Font>,
{
    SelectableMarkdown {
        items: items.into_iter().collect(),
        settings: settings.into(),
        highlights: Vec::new(),
        _message: std::marker::PhantomData,
        _renderer: std::marker::PhantomData,
    }
}

impl<Message, Renderer> SelectableMarkdown<Message, Renderer>
where
    Renderer: iced::advanced::text::Renderer<Paragraph = ConcreteP, Font = Font>,
{
    /// Highlight every occurrence of `pattern` using the given color function.
    /// Silently does nothing if `pattern` is empty.
    pub fn highlight_str(
        mut self,
        pattern: impl Into<String>,
        color: impl Fn(&Theme) -> Color + 'static,
    ) -> Self {
        let pattern = pattern.into();
        if !pattern.is_empty() {
            self.highlights.push((pattern, Arc::new(color)));
        }
        self
    }
}

fn collect_item_spans<Message>(
    item: &Item<Message>,
    settings: Settings,
    out: &mut Vec<text::Span<'static, Message>>,
) where
    Message: Clone,
{
    let nl = || -> text::Span<'static, Message> { span("\n") };

    match item {
        Item::Heading(level, heading_text) => {
            let size = match level {
                pulldown_cmark::HeadingLevel::H1 => settings.h1_size,
                pulldown_cmark::HeadingLevel::H2 => settings.h2_size,
                pulldown_cmark::HeadingLevel::H3 => settings.h3_size,
                pulldown_cmark::HeadingLevel::H4 => settings.h4_size,
                pulldown_cmark::HeadingLevel::H5 => settings.h5_size,
                pulldown_cmark::HeadingLevel::H6 => settings.h6_size,
            };

            for text_span in heading_text.spans(settings.style).iter() {
                out.push(text_span.clone().size(size));
            }

            out.push(nl());
        }
        Item::Paragraph(paragraph_text) => {
            for text_span in paragraph_text.spans(settings.style).iter() {
                out.push(text_span.clone());
            }

            out.push(nl());
        }
        Item::CodeBlock(code) => {
            out.push(span(code.clone()).font(settings.style.code_block_font));

            out.push(nl());
        }
        Item::List { start, bullets } => {
            for (bullet_idx, bullet) in bullets.iter().enumerate() {
                match start {
                    None => out.push(span("• ")),
                    Some(start_num) => {
                        out.push(span(format!("{}. ", start_num + bullet_idx as u64)));
                    }
                }

                for sub in bullet.items() {
                    collect_item_spans(sub, settings, out);
                }
            }
        }
        Item::Rule => {
            out.push(span("───────────────────────────────────────────\n"));
        }
    }
}

impl<'a, Message, Renderer> From<SelectableMarkdown<Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::text::Renderer<Paragraph = ConcreteP, Font = Font> + 'a,
    Message: 'static + Clone,
{
    fn from(markdown: SelectableMarkdown<Message, Renderer>) -> Self {
        let settings = markdown.settings;

        let mut all_spans: Vec<text::Span<'static, Message>> = Vec::new();

        let mut rule_lines = HashSet::new();
        let mut heading_lines = HashSet::new();

        let mut prev_was_heading = false;

        for (item_idx, item) in markdown.items.iter().enumerate() {
            if item_idx > 0 && !prev_was_heading {
                all_spans.push(span("\n"));
            }

            if matches!(item, Item::Heading(..)) {
                let heading_line = all_spans
                    .iter()
                    .map(|span| {
                        span.text
                            .chars()
                            .filter(|&character| character == '\n')
                            .count()
                    })
                    .sum();

                heading_lines.insert(heading_line);
            }

            collect_item_spans(item, settings, &mut all_spans);

            prev_was_heading = matches!(item, Item::Heading(..));

            if prev_was_heading {
                // The next line index = number of '\n' chars pushed so far.
                // Insert an empty line for the rule to occupy.
                let rule_line: usize = all_spans
                    .iter()
                    .map(|span| {
                        span.text
                            .chars()
                            .filter(|&character| character == '\n')
                            .count()
                    })
                    .sum();

                rule_lines.insert(rule_line);

                all_spans.push(span("\n"));
            }
        }

        let spans_arc: Arc<[text::Span<'static, Message>]> = all_spans.into();

        let mut rich_text = SelectableRichText::new(spans_arc)
            .with_rule_lines(rule_lines)
            .with_heading_lines(heading_lines);

        for (pattern, _color_fn) in &markdown.highlights {
            rich_text = rich_text.highlight_str(pattern);
        }

        Element::from(rich_text)
    }
}
