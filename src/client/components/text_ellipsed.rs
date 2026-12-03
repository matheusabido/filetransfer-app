use std::rc::Rc;

use iced::{
    Element, Font, Length, Pixels, Theme,
    alignment::Vertical,
    widget::{responsive, text, text::Wrapping},
};

const DEFAULT_TEXT_SIZE: f32 = 16.0;
const CHAR_WIDTH_FACTOR: f32 = 0.6;

#[derive(Debug, Clone, Copy, Default)]
pub enum Ellipsis {
    #[default]
    End,
    Start,
}

pub struct TextEllipsed<'a> {
    content: String,
    size: Option<f32>,
    font: Font,
    width: Length,
    height: Length,
    align_x: text::Alignment,
    align_y: Vertical,
    ellipsis: Ellipsis,
    style: Option<Rc<dyn Fn(&Theme) -> text::Style + 'a>>,
}

pub fn text_ellipsed<'a>(content: impl Into<String>) -> TextEllipsed<'a> {
    TextEllipsed {
        content: content.into(),
        size: None,
        font: Font::MONOSPACE,
        width: Length::Fill,
        height: Length::Shrink,
        align_x: text::Alignment::Default,
        align_y: Vertical::Top,
        ellipsis: Ellipsis::default(),
        style: None,
    }
}

impl<'a> TextEllipsed<'a> {
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into().0);
        self
    }

    pub fn font(mut self, font: impl Into<Font>) -> Self {
        self.font = font.into();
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

    pub fn align_x(mut self, alignment: impl Into<text::Alignment>) -> Self {
        self.align_x = alignment.into();
        self
    }

    pub fn align_y(mut self, alignment: impl Into<Vertical>) -> Self {
        self.align_y = alignment.into();
        self
    }

    pub fn ellipsis(mut self, ellipsis: Ellipsis) -> Self {
        self.ellipsis = ellipsis;
        self
    }

    pub fn style(mut self, style: impl Fn(&Theme) -> text::Style + 'a) -> Self {
        self.style = Some(Rc::new(style));
        self
    }
}

fn truncate(s: &str, max: usize, ellipsis: Ellipsis) -> String {
    let count = s.chars().count();
    if count <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }

    let keep = max - 1;
    match ellipsis {
        Ellipsis::End => s.chars().take(keep).chain(['…']).collect(),
        Ellipsis::Start => ['…'].into_iter().chain(s.chars().skip(count - keep)).collect(),
    }
}

fn fill_unless_shrink(length: Length) -> Length {
    if length == Length::Shrink {
        Length::Shrink
    } else {
        Length::Fill
    }
}

impl<'a, Message: 'a> From<TextEllipsed<'a>> for Element<'a, Message> {
    fn from(t: TextEllipsed<'a>) -> Self {
        let TextEllipsed {
            content,
            size,
            font,
            width,
            height,
            align_x,
            align_y,
            ellipsis,
            style,
        } = t;

        responsive(move |bounds| {
            let px = size.unwrap_or(DEFAULT_TEXT_SIZE);
            let max = (bounds.width / (px * CHAR_WIDTH_FACTOR)).floor() as usize;

            let mut t = text(truncate(&content, max, ellipsis))
                .font(font)
                .wrapping(Wrapping::None)
                .width(fill_unless_shrink(width))
                .height(fill_unless_shrink(height))
                .align_x(align_x)
                .align_y(align_y);
            if let Some(size) = size {
                t = t.size(size);
            }
            if let Some(style) = &style {
                let style = Rc::clone(style);
                t = t.style(move |theme: &Theme| style(theme));
            }
            t.into()
        })
        .width(width)
        .height(height)
        .into()
    }
}
