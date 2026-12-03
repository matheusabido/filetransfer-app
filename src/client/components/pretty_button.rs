use iced::{Background, Font, Theme};
use iced::widget::{Button, button};
use iced::widget::text;

pub fn primary_button<'a, Message: 'a>(button_text: &'a str, loading: bool) -> Button<'a, Message> {
    button(text(button_text)
        .font(Font::MONOSPACE).size(14))
        .style(move |theme: &Theme, status: button::Status| button::Style {
            background: Some(Background::Color(match status {
                _ if loading => theme.extended_palette().primary.weak.color,
                button::Status::Pressed => theme.extended_palette().primary.strong.color,
                button::Status::Hovered => theme.extended_palette().primary.weak.color,
                _ => theme.palette().primary,
            })),
            text_color: theme.palette().text,
            border: iced::Border::default().rounded(8),
            ..button::Style::default()
        })
}

pub fn secondary_button<'a, Message: 'a>(button_text: &'a str, loading: bool) -> Button<'a, Message> {
    button(text(button_text)
        .font(Font::MONOSPACE).size(14))
        .style(move |theme: &Theme, status: button::Status| button::Style {
            background: Some(Background::Color(match status {
                _ if loading => theme.extended_palette().primary.weak.color,
                button::Status::Pressed => theme.extended_palette().secondary.strong.color,
                button::Status::Hovered => theme.extended_palette().secondary.weak.color,
                _ => theme.extended_palette().secondary.base.color,
            })),
            text_color: theme.palette().text,
            border: iced::Border::default().rounded(8),
            ..button::Style::default()
        })
}