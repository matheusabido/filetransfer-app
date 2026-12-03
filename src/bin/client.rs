use std::env;

use filetransfer_app::{
    Browseable, File, client::{
        client, components::{file_item, peer_title, text_ellipsed},
    },
};
use iced::{
    Background, Element, Font, Length, Padding, Size, Task, Theme, widget::{
        button, center, column, container, mouse_area, opaque, responsive, row, scrollable, space,
        stack, text,
    }, window,
};

#[derive(Default)]
struct State {
    client_files: Vec<File>,
    server_files: Option<Vec<File>>,
    current_server_path: String,

    file_to_send: Option<File>,
    sending_file: bool,
    
    error_message: Option<String>
}

#[derive(Debug, Clone)]
enum Msg {
    ClientOpen(File),
    ServerOpen(File),
    CloseModal,
    SendFile(File),
    FileSent(Result<(), String>),
    FilesReceived(Result<Vec<File>, String>),
    CloseError,
}

fn update(state: &mut State, msg: Msg) -> Task<Msg> {
    match msg {
        Msg::ClientOpen(file) => {
            if file.is_dir {
                let canonicalized = std::fs::canonicalize(file.path.clone())
                    .map(|p| p.as_path().to_string_lossy().into())
                    .unwrap_or_else(|_| file.path.clone());

                match client::Client::default().get_files_from(&canonicalized) {
                    Ok(files) => {
                        state.client_files = files;
                    }
                    Err(_) => {
                        println!("Could not open {}", file.path);
                    }
                }
            } else {
                state.file_to_send = Some(file);
            }
        }
        Msg::ServerOpen(file) => {
            if file.is_dir {
                state.current_server_path = file.path.clone();
                return Task::perform(async move {
                    client::Client::fetch_files_from_server(&file.path).await.map_err(|e| e.to_string())
                }, Msg::FilesReceived);
            } else {
                println!("todo");
            }
        }
        Msg::CloseModal => {
            if !state.sending_file {
                state.file_to_send = None;
            }
        },
        Msg::SendFile(file) => {
            state.sending_file = true;
            let destination = state.current_server_path.clone();
            return Task::perform(async move {
                client::Client::send_file_to_server(&file, Some(destination)).await.map_err(|e| e.to_string())
            }, Msg::FileSent);
        },
        Msg::FileSent(result) => {
            state.sending_file = false;
            state.file_to_send = None;

            match result {
                Ok(()) => return Task::done(Msg::ServerOpen(File {
                    path: state.current_server_path.clone(),
                    is_dir: true,
                })),
                Err(e) => state.error_message = Some(e.to_string()),
            }
        }
        Msg::FilesReceived(result) => {
            match result {
                Ok(files) => {
                    state.server_files = Some(files);
                }
                Err(e) => {
                    state.error_message = Some(e)
                }
            }
        }
        Msg::CloseError => {
            state.error_message = None;
        }
    }

    Task::none()
}

fn view(state: &State) -> Element<'_, Msg> {
    responsive(|viewport| {
        let padding = 16.0;
        let peer_width = viewport.width / 2.0 - padding * 2.0;

        let server_section = match state.server_files.clone() {
            Some(files) => {
                column![
                    peer_title("Servidor"),
                    scrollable(column(files.iter().map(|file| {
                        file_item(&file.path, file.is_dir, Msg::ServerOpen(file.clone()))
                    })))
                ]
            }
            None => {
                column![
                    peer_title("Servidor"),
                    text_ellipsed("Nenhum arquivo encontrado").size(12),
                ].spacing(16)
            }
        };

        let base = row![
            column![
                peer_title("Seu computador"),
                scrollable(column(state.client_files.iter().map(|file| {
                    file_item(&file.path, file.is_dir, Msg::ClientOpen(file.clone()))
                })))
                .height(Length::Fill),
            ]
            .width(peer_width),
            server_section.width(peer_width),
        ]
        .spacing(8)
        .padding(Padding::new(padding));

        match state.error_message.clone() {
            Some(error_message) => {
                let error_modal = opaque(
                    mouse_area(
                        center(
                            opaque(
                                container(
                                    column![
                                        text_ellipsed("Erro!"),
                                        text_ellipsed(error_message).size(14),
                                        row![
                                            space::horizontal(),
                                            button(text("Ok")
                                                .font(Font::MONOSPACE)
                                                .size(14))
                                                .style(|theme: &Theme, status: button::Status| button::Style {
                                                    background: Some(Background::Color(match status {
                                                        _ if state.sending_file => theme.extended_palette().primary.weak.color,
                                                        button::Status::Pressed => theme.extended_palette().primary.strong.color,
                                                        button::Status::Hovered => theme.extended_palette().primary.weak.color,
                                                        _ => theme.palette().primary,
                                                    })),
                                                    text_color: theme.palette().text,
                                                    border: iced::Border::default().rounded(8),
                                                    ..button::Style::default()
                                                })
                                                .on_press(Msg::CloseError),
                                        ]
                                    ]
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
                            ),
                        ),
                    )
                    .on_press(Msg::CloseError),
                );
                return stack![base, error_modal].into();
            }
            _ => {}
        }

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
                            text(file.path.clone()).size(12).font(Font::MONOSPACE),
                        ],
                        row![
                            space::horizontal(),
                            button(text("Cancelar").font(Font::MONOSPACE).size(14))
                                .style(|theme: &Theme, status: button::Status| button::Style {
                                    background: Some(Background::Color(match status {
                                        _ if state.sending_file => theme.extended_palette().secondary.weak.color,
                                        button::Status::Pressed => theme.extended_palette().secondary.strong.color,
                                        button::Status::Hovered => theme.extended_palette().secondary.weak.color,
                                        _ => theme.extended_palette().secondary.base.color,
                                    })),
                                    border: iced::Border::default().rounded(8),
                                    text_color: theme.palette().text,
                                    ..button::Style::default()
                                })
                                .on_press(Msg::CloseModal),
                            button(text("Enviar").font(Font::MONOSPACE).size(14))
                                .style(|theme: &Theme, status: button::Status| button::Style {
                                    background: Some(Background::Color(match status {
                                        _ if state.sending_file => theme.extended_palette().primary.weak.color,
                                        button::Status::Pressed => theme.extended_palette().primary.strong.color,
                                        button::Status::Hovered => theme.extended_palette().primary.weak.color,
                                        _ => theme.palette().primary,
                                    })),
                                    text_color: theme.palette().text,
                                    border: iced::Border::default().rounded(8),
                                    ..button::Style::default()
                                })
                                .on_press_with(|| {
                                    if state.file_to_send.is_none() {
                                        return Msg::CloseModal;
                                    }
                                    Msg::SendFile(state.file_to_send.clone().unwrap())
                                })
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

fn get_initial_state() -> (State, Task<Msg>) {
    let pwd = env::current_dir().unwrap();
    let files = client::Client::default()
        .get_files_from(pwd.as_path().to_string_lossy().as_ref())
        .unwrap();

    let state = State {
        client_files: files,
        current_server_path: "/".into(),
        server_files: None,
        file_to_send: None,
        sending_file: false,
        error_message: None,
    };

    let task = Task::done(Msg::ServerOpen(File { path: "/".into(), is_dir: true }));

    (state, task)
}
