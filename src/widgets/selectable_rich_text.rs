use std::{collections::HashSet, sync::Arc};

use iced::{
    Color, Element,
    Length::{self, Shrink},
    Pixels, Theme,
    advanced::{
        Clipboard, Layout, Shell, Widget,
        clipboard::Kind as ClipboardKind,
        layout::{Limits, Node},
        mouse::{Click, click},
        renderer,
        text::Paragraph as ParagraphTrait,
        widget::tree::{self, Tree},
    },
    alignment,
    event::Event,
    font::Font,
    keyboard,
    mouse::{self, Cursor, Interaction},
    widget::text::{LineHeight, Shaping, Span, Wrapping},
};
use iced_graphics::{core, text::Paragraph};
use regex::Regex;

use crate::widgets::text_utils;

/// Rich text that can be drag click selected and copied to the clipboard.
pub struct SelectableRichText<Message> {
    spans: Arc<[Span<'static, Message>]>,

    size: Option<Pixels>,
    width: Length,

    font: Option<Font>,

    computed_highlights: Vec<(usize, usize, usize)>,
    rule_lines: HashSet<usize>,
    heading_lines: HashSet<usize>,
}

struct SelectableRichTextState<Message> {
    paragraph: Paragraph,

    previous_spans: Option<Arc<[Span<'static, Message>]>>,

    selection: Option<((usize, usize), (usize, usize))>,
    last_click: Option<Click>,
    is_dragging: bool,
}

impl<Message> SelectableRichText<Message> {
    pub fn new(spans: Arc<[Span<'static, Message>]>) -> Self {
        Self {
            spans,
            size: None,
            width: Shrink,
            font: None,
            computed_highlights: Vec::new(),
            rule_lines: HashSet::new(),
            heading_lines: HashSet::new(),
        }
    }

    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into());
        self
    }

    pub fn font(mut self, font: impl Into<Font>) -> Self {
        self.font = Some(font.into());
        self
    }

    pub fn with_rule_lines(mut self, rule_lines: HashSet<usize>) -> Self {
        self.rule_lines = rule_lines;
        self
    }

    pub fn with_heading_lines(mut self, heading_lines: HashSet<usize>) -> Self {
        self.heading_lines = heading_lines;
        self
    }

    pub fn highlight_str(mut self, pattern: &str) -> Self {
        if pattern.is_empty() {
            return self;
        }

        let Ok(regex) = Regex::new(&format!("(?i){}", pattern)) else {
            return self;
        };

        let content: String = self.spans.iter().map(|span| span.text.as_ref()).collect();

        for (line_idx, line) in content.split('\n').enumerate() {
            if self.heading_lines.contains(&line_idx) {
                continue;
            }

            for mat in regex.find_iter(line) {
                self.computed_highlights
                    .push((line_idx, mat.start(), mat.end()));
            }
        }

        self
    }
}

impl<Message, R> Widget<Message, Theme, R> for SelectableRichText<Message>
where
    R: iced::advanced::text::Renderer<Paragraph = Paragraph, Font = iced::Font>,
    Message: 'static + Clone,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SelectableRichTextState<Message>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SelectableRichTextState::<Message> {
            paragraph: Paragraph::default(),
            previous_spans: None,
            selection: None,
            last_click: None,
            is_dragging: false,
        })
    }

    fn size(&self) -> iced::Size<Length> {
        iced::Size {
            width: self.width,
            height: Length::Shrink,
        }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let state = tree
            .state
            .downcast_mut::<SelectableRichTextState<Message>>();

        let bounds = limits.max();
        let size = self.size.unwrap_or_else(|| renderer.default_size());
        let font = self.font.unwrap_or_else(|| renderer.default_font());

        // The potentially new paragraph spans.
        let paragraph_spans = core::Text {
            content: self.spans.as_ref(),
            bounds,
            size,
            line_height: LineHeight::default(),
            font,
            align_x: core::text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::default(),
        };

        // Check if the spans changed. If there wasnt a previous span, mark that it changed anyways.
        let spans_changed = match &state.previous_spans {
            Some(previous_spans) => self.spans.as_ref() != previous_spans.as_ref(),
            None => true,
        };

        if spans_changed {
            state.paragraph = Paragraph::with_spans(paragraph_spans);
            state.previous_spans = Some(self.spans.clone());

            // New text means clear the previously highlight selected text.
            state.selection = None;
        } else {
            // Check the current paragraph against the current bounds and size.
            // They may have changed, even if the spans are the same.
            match state.paragraph.compare(core::Text {
                content: (),
                bounds,
                size,
                line_height: LineHeight::default(),
                font,
                align_x: core::text::Alignment::Default,
                align_y: alignment::Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::default(),
            }) {
                core::text::Difference::None => {}

                core::text::Difference::Bounds => {
                    state.paragraph.resize(bounds);
                }
                core::text::Difference::Shape => {
                    state.paragraph = Paragraph::with_spans(paragraph_spans);
                }
            }
        }

        // Resolve the node size to be as small as possible to make everyone happy.
        let min_bounds = state.paragraph.min_bounds();

        Node::new(limits.resolve(self.width, Length::Shrink, min_bounds))
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: Cursor,
        viewport: &iced::Rectangle,
    ) {
        let state = tree
            .state
            .downcast_ref::<SelectableRichTextState<Message>>();
        let bounds = layout.bounds();
        let buffer = state.paragraph.buffer();

        let highlight_color = theme.extended_palette().primary.weak.color;

        // Draw pattern highlights and selection using layout_runs() so each visual line
        // gets its actual pixel y position and height, which vary when spans have
        // different font sizes (e.g. headings vs body text).
        for run in buffer.layout_runs() {
            let run_top = bounds.y + run.line_top;

            let run_bottom = run_top + run.line_height;

            if run_bottom < viewport.y || run_top > viewport.y + viewport.height {
                continue;
            }

            // Pattern highlights
            for &(line_idx, from, to) in &self.computed_highlights {
                if run.line_i == line_idx {
                    fill_run_quad(renderer, bounds, &run, from, to, highlight_color);
                }
            }

            // Selection highlight
            if let Some(((anchor_line, anchor_idx), (focus_line, focus_idx))) = state.selection {
                let ((start_line, start_idx), (end_line, end_idx)) =
                    text_utils::normalize_selection(anchor_line, anchor_idx, focus_line, focus_idx);

                if (start_line, start_idx) < (end_line, end_idx)
                    && run.line_i >= start_line
                    && run.line_i <= end_line
                {
                    let from = if run.line_i == start_line {
                        start_idx
                    } else {
                        0
                    };

                    let to = if run.line_i == end_line {
                        end_idx
                    } else {
                        buffer.lines[run.line_i].text().len()
                    };

                    fill_run_quad(renderer, bounds, &run, from, to, highlight_color);
                }
            }

            // Heading rules — drawn as a full-width 1px quad centered in the empty rule line
            if self.rule_lines.contains(&run.line_i) {
                let rule_color = theme.extended_palette().background.strong.color;
                let mid_y = bounds.y + run.line_top + run.line_height / 2.0;
                renderer.fill_quad(
                    iced::advanced::renderer::Quad {
                        bounds: iced::Rectangle {
                            x: bounds.x,
                            y: mid_y,
                            width: bounds.width,
                            height: 2.0,
                        },
                        ..iced::advanced::renderer::Quad::default()
                    },
                    rule_color,
                );
            }
        }

        let anchor = bounds.anchor(
            state.paragraph.min_bounds(),
            state.paragraph.align_x(),
            state.paragraph.align_y(),
        );
        renderer.fill_paragraph(&state.paragraph, anchor, style.text_color, *viewport);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: Cursor,
        _renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &iced::Rectangle,
    ) {
        let state = tree
            .state
            .downcast_mut::<SelectableRichTextState<Message>>();

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(mouse_pos) = cursor.position_in(layout.bounds()) {
                    let click = Click::new(mouse_pos, mouse::Button::Left, state.last_click);

                    if let Some(sel) =
                        text_utils::selection_from_click(state.paragraph.buffer(), click, mouse_pos)
                    {
                        state.selection = Some(sel);

                        if click.kind() == click::Kind::Single {
                            state.is_dragging = true;
                        }
                    } else {
                        state.selection = None;
                    }

                    state.last_click = Some(click);
                } else {
                    state.selection = None;
                }

                shell.request_redraw();
            }

            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if state.is_dragging
                    && state.last_click.map(|click| click.kind()) == Some(click::Kind::Single)
                    && let Some(mouse_pos) = cursor.position_in(layout.bounds())
                    && let Some(((anchor_line, anchor_idx), _)) = state.selection
                    && let Some(new_sel) = text_utils::selection_from_drag(
                        state.paragraph.buffer(),
                        (anchor_line, anchor_idx),
                        mouse_pos,
                    )
                {
                    state.selection = Some(new_sel);
                    shell.request_redraw();
                }
            }

            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.is_dragging = false;
            }

            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Character(character),
                modifiers,
                ..
            }) if character.as_str() == "c" && modifiers.command() => {
                if let Some(((anchor_line, anchor_idx), (focus_line, focus_idx))) = state.selection
                    && let Some(text) = text_utils::extract_selection_text(
                        state.paragraph.buffer(),
                        anchor_line,
                        anchor_idx,
                        focus_line,
                        focus_idx,
                    )
                {
                    clipboard.write(ClipboardKind::Standard, text);
                }
            }

            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: Cursor,
        _viewport: &iced::Rectangle,
        _renderer: &R,
    ) -> Interaction {
        if cursor.is_over(layout.bounds()) {
            Interaction::Text
        } else {
            Interaction::default()
        }
    }
}

impl<'a, Message, R> From<SelectableRichText<Message>> for Element<'a, Message, Theme, R>
where
    R: iced::advanced::text::Renderer<Paragraph = Paragraph, Font = iced::Font> + 'a,
    Message: 'static + Clone,
{
    fn from(widget: SelectableRichText<Message>) -> Self {
        Element::new(widget)
    }
}

fn fill_run_quad<R>(
    renderer: &mut R,
    bounds: iced::Rectangle,
    run: &cosmic_text::LayoutRun<'_>,
    from: usize,
    to: usize,
    color: Color,
) where
    R: iced::advanced::text::Renderer<Paragraph = Paragraph, Font = iced::Font>,
{
    let (x_pos, width) = text_utils::highlight_run(run, from, to);

    if width > 0.0 {
        renderer.fill_quad(
            renderer::Quad {
                bounds: iced::Rectangle {
                    x: bounds.x + x_pos,
                    y: bounds.y + run.line_top,
                    width,
                    height: run.line_height,
                },
                ..renderer::Quad::default()
            },
            color,
        );
    }
}
