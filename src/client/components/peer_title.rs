use iced::{Alignment, Element, Font, Length, font::Weight};

use crate::client::components::text_ellipsed::text_ellipsed;

pub fn peer_title<'a, Message: 'a>(title: &'a str) -> Element<'a, Message> {
    text_ellipsed(title)
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .font(Font {
            weight: Weight::Bold,
            ..Font::DEFAULT
        })
        .into()
}