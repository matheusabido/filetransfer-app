use iced::{
    Alignment, Background, Element, Font, Length, Padding, Theme,
    font::Weight,
    widget::{column, container, row, svg, text},
};

use super::text_ellipsed::{Ellipsis, text_ellipsed};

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

const FOLDER_ICON: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/assets/folder.svg"
));
const FILE_ICON: &[u8] =
    include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets/file.svg"));

pub fn file_item<'a, Message: 'a>(
    file_name: &'a str,
    path: &'a str,
    is_dir: bool,
) -> Element<'a, Message> {
    let bytes = if is_dir { FOLDER_ICON } else { FILE_ICON };
    let icon = svg(svg::Handle::from_memory(bytes)).width(20).height(20);

    row![
        container(
            icon.style(|theme: &Theme, _| svg::Style {
                color: Some(theme.palette().text)
            })
            .width(32)
            .height(32)
        )
        .style(|theme: &Theme| container::Style {
            background: Some(Background::Color(theme.palette().primary)),
            border: iced::Border::default().rounded(8),
            ..container::Style::default()
        })
        .padding(Padding::new(4.0)),
        column![
            text_ellipsed(file_name),
            text_ellipsed(path)
                .size(12)
                .ellipsis(Ellipsis::Start)
                .style(|theme: &Theme| text::Style {
                    color: Some(theme.palette().text.scale_alpha(0.7)),
                })
        ]
    ]
    .spacing(8)
    .into()
}
