use crate::wrap::WrapMode;
use ratatui_core::layout::Alignment;
use ratatui_core::style::{Color, Modifier, Style};
use ratatui_core::text::Text;
use ratatui_widgets::block::Block;
use std::borrow::Borrow;

pub struct TextArea<'a, Content = &'a str, Message = ()>
where
    Content: Borrow<str> + 'a,
{
    pub(crate) content: Content,
    pub(crate) block: Option<Block<'a>>,
    pub(crate) style: Style,
    pub(crate) cursor_style: Style,
    pub(crate) cursor_line_style: Style,
    pub(crate) line_number_style: Option<Style>,
    pub(crate) select_style: Style,
    pub(crate) alignment: Alignment,
    pub(crate) wrap_mode: WrapMode,
    pub(crate) tab_len: u8,
    pub(crate) hard_tab_indent: bool,
    pub(crate) placeholder: Text<'a>,
    pub(crate) mask: Option<char>,
    pub(crate) focus: bool,
    pub(crate) on_input: fn(String) -> Message,
    pub(crate) on_submit: Option<fn(String) -> Message>,
}

impl<'a, Content, Message> TextArea<'a, Content, Message>
where
    Content: Borrow<str> + 'a,
{
    pub fn new(content: Content, on_input: fn(String) -> Message) -> Self {
        Self {
            content,
            block: None,
            style: Style::default(),
            cursor_style: Style::default().add_modifier(Modifier::REVERSED),
            cursor_line_style: Style::default().add_modifier(Modifier::UNDERLINED),
            line_number_style: None,
            select_style: Style::default().bg(Color::LightBlue),
            alignment: Alignment::Left,
            wrap_mode: WrapMode::None,
            tab_len: 4,
            hard_tab_indent: false,
            placeholder: Text::default(),
            mask: None,
            focus: false,
            on_input,
            on_submit: None,
        }
    }

    pub fn content(&self) -> &str {
        self.content.borrow()
    }

    pub fn on_input_fn(&self) -> fn(String) -> Message {
        self.on_input
    }

    pub fn on_submit_fn(&self) -> Option<fn(String) -> Message> {
        self.on_submit
    }

    #[must_use]
    pub fn on_submit(mut self, f: fn(String) -> Message) -> Self {
        self.on_submit = Some(f);
        self
    }

    #[must_use]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    #[must_use]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    #[must_use]
    pub fn cursor_style(mut self, style: Style) -> Self {
        self.cursor_style = style;
        self
    }

    #[must_use]
    pub fn cursor_line_style(mut self, style: Style) -> Self {
        self.cursor_line_style = style;
        self
    }

    #[must_use]
    pub fn line_number_style(mut self, style: Style) -> Self {
        self.line_number_style = Some(style);
        self
    }

    #[must_use]
    pub fn select_style(mut self, style: Style) -> Self {
        self.select_style = style;
        self
    }

    #[must_use]
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    #[must_use]
    pub fn wrap_mode(mut self, mode: WrapMode) -> Self {
        self.wrap_mode = mode;
        self
    }

    #[must_use]
    pub fn tab_length(mut self, len: u8) -> Self {
        self.tab_len = len;
        self
    }

    #[must_use]
    pub fn hard_tab_indent(mut self, enabled: bool) -> Self {
        self.hard_tab_indent = enabled;
        self
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Text<'a>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn mask(mut self, mask: char) -> Self {
        self.mask = Some(mask);
        self
    }

    #[must_use]
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }

    pub fn is_focused(&self) -> bool {
        self.focus
    }

    pub fn tab_len(&self) -> u8 {
        self.tab_len
    }

    pub fn is_hard_tab_indent(&self) -> bool {
        self.hard_tab_indent
    }
}
