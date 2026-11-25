use iced::{
    Alignment, Background, Element, Font, Length, Padding, Theme,
    font::Weight,
    widget::{button, column, container, row, svg, text},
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

pub fn file_item<'a, Message: Clone + 'a>(
    path: &str,
    is_dir: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let bytes = if is_dir { FOLDER_ICON } else { FILE_ICON };
    let icon = svg(svg::Handle::from_memory(bytes)).width(20).height(20);
    let file_name = path.split('/').last().unwrap_or(path);

    let content = row![
        container(
            icon.style(|theme: &Theme, _| svg::Style {
                color: Some(theme.palette().text)
            })
            .width(28)
            .height(28)
        )
        .style(|theme: &Theme| container::Style {
            background: Some(Background::Color(theme.palette().primary)),
            border: iced::Border::default().rounded(8),
            ..container::Style::default()
        })
        .padding(Padding::new(4.0)),
        column![
            text_ellipsed(file_name).size(14),
            text_ellipsed(path)
                .size(12)
                .ellipsis(Ellipsis::Start)
                .style(|theme: &Theme| text::Style {
                    color: Some(theme.palette().text.scale_alpha(0.7)),
                })
        ]
    ]
    .align_y(Alignment::Center)
    .spacing(8);

    button(content)
        .on_press(on_press)
        .width(Length::Fill)
        .padding(8)
        .style(|theme: &Theme, status| {
            let palette = theme.extended_palette();
            let background = match status {
                button::Status::Hovered => Some(palette.background.weak.color.into()),
                button::Status::Pressed => Some(palette.background.strong.color.into()),
                _ => None,
            };

            button::Style {
                background,
                text_color: palette.background.base.text,
                border: iced::Border::default().rounded(8),
                ..button::Style::default()
            }
        })
        .into()
}
