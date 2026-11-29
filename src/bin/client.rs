use std::env;

use filetransfer_app::{
    Browseable, File,
    client::{
        browser,
        components::{file_item, peer_title},
        text_ellipsed::text_ellipsed,
    },
};
use iced::{
    Background, Element, Font, Length, Padding, Size, Theme,
    widget::{
        button, center, column, container, mouse_area, opaque, responsive, row, scrollable, space,
        stack, text,
    },
    window,
};

#[derive(Default)]
struct State {
    client_files: Vec<File>,
    file_to_send: Option<File>,
}

#[derive(Debug, Clone)]
enum Msg {
    ClientOpen(File),
    ServerOpen(File),
    CloseModal,
    Wee,
}

fn update(state: &mut State, msg: Msg) {
    match msg {
        Msg::ClientOpen(file) => {
            if file.is_dir {
                let path = std::fs::canonicalize(file.path.as_path());
                match browser::ClientBrowser::get_files_from(
                    path.unwrap_or_else(|_| file.path.clone())
                        .to_string_lossy()
                        .as_ref(),
                ) {
                    Ok(files) => {
                        state.client_files = files;
                    }
                    Err(_) => {
                        println!("Could not open {}", file.path.display());
                    }
                }
            } else {
                state.file_to_send = Some(file);
            }
        }
        Msg::ServerOpen(file) => {
            println!("{}", file.path.display());
        }
        Msg::CloseModal => {
            state.file_to_send = None;
        }
        Msg::Wee => {
            println!("Wee");
        }
    }
}

fn view(state: &State) -> Element<'_, Msg> {
    responsive(|viewport| {
        let padding = 16.0;
        let peer_width = viewport.width / 2.0 - padding * 2.0;

        let base = row![
            column![
                peer_title("Seu computador"),
                scrollable(column(state.client_files.iter().map(|file| {
                    file_item(
                        &file.path.to_string_lossy(),
                        file.is_dir,
                        Msg::ClientOpen(file.clone()),
                    )
                })))
                .height(Length::Fill),
            ]
            .width(peer_width),
            column![
                peer_title("Servidor"),
                file_item(
                    "batata/teste1",
                    false,
                    Msg::ServerOpen(File {
                        path: std::path::PathBuf::from("batata/teste1"),
                        is_dir: false,
                    })
                )
            ]
            .width(peer_width),
        ]
        .spacing(8)
        .padding(Padding::new(padding));

        if state.file_to_send.is_none() {
            return base.into();
        }

        let file = state.file_to_send.as_ref().unwrap();
        let confirmation_modal = opaque(
            mouse_area(center(opaque(
                container(
                    column![
                        column![
                            text_ellipsed("Deseja enviar este arquivo ao servidor?"),
                            text(file.path.display().to_string())
                                .size(12)
                                .font(Font::MONOSPACE),
                        ],
                        row![
                            space::horizontal(),
                            button("Cancelar")
                                .style(|theme: &Theme, status: button::Status| button::Style {
                                    background: Some(match status {
                                        button::Status::Pressed => Background::Color(
                                            theme.extended_palette().secondary.strong.color,
                                        ),
                                        button::Status::Hovered => Background::Color(
                                            theme.extended_palette().secondary.weak.color,
                                        ),
                                        _ => Background::Color(
                                            theme.extended_palette().secondary.base.color,
                                        ),
                                    }),
                                    border: iced::Border::default().rounded(8),
                                    text_color: theme.palette().text,
                                    ..button::Style::default()
                                })
                                .on_press(Msg::CloseModal),
                            button("Enviar")
                                .style(|theme: &Theme, status: button::Status| button::Style {
                                    background: Some(match status {
                                        button::Status::Pressed => Background::Color(
                                            theme.extended_palette().primary.strong.color,
                                        ),
                                        button::Status::Hovered => Background::Color(
                                            theme.extended_palette().primary.weak.color,
                                        ),
                                        _ => Background::Color(theme.palette().primary),
                                    }),
                                    text_color: theme.palette().text,
                                    border: iced::Border::default().rounded(8),
                                    ..button::Style::default()
                                })
                                .on_press(Msg::CloseModal),
                        ]
                        .spacing(8)
                    ]
                    .spacing(8),
                )
                .padding(16)
                .style(|theme| container::Style {
                    background: Some(Background::Color(
                        theme.extended_palette().background.weak.color,
                    )),
                    border: iced::Border::default().rounded(24),
                    ..container::Style::default()
                })
                .width((viewport.width / 2.0).min(800.0)),
            )))
            .on_press(Msg::CloseModal),
        );

        return stack![base, confirmation_modal].width(Length::Fill).into();
    })
    .into()
}

fn main() -> iced::Result {
    iced::application(get_initial_state, update, view)
        .window(window::Settings {
            size: Size::new(1000.0, 700.0), // tamanho inicial
            min_size: Some(Size::new(600.0, 400.0)),
            ..window::Settings::default()
        })
        .run()
}

fn get_initial_state() -> State {
    let pwd = env::current_dir().unwrap();
    let files =
        browser::ClientBrowser::get_files_from(pwd.as_path().to_string_lossy().as_ref()).unwrap();

    State {
        client_files: files,
        file_to_send: None,
    }
}
