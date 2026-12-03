use std::env;

use filetransfer_app::{
    Browseable, File, client::{
        client, components::{file_item, peer_title, primary_button, secondary_button, text_ellipsed},
    },
};
use iced::{
    Background, Element, Font, Length, Padding, Size, Task, widget::{
        Column, Row, center, column, container, mouse_area, opaque, responsive, row, scrollable, space, stack, text,
    }, window,
};

#[derive(Default)]
struct App {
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
    OpenActions(File),
    Print(String),
}

impl App {
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::ClientOpen(file) => {
                if file.is_dir {
                    let canonicalized = std::fs::canonicalize(file.path.clone())
                        .map(|p| p.as_path().to_string_lossy().into())
                        .unwrap_or_else(|_| file.path.clone());

                    match client::Client::default().get_files_from(&canonicalized) {
                        Ok(files) => {
                            self.client_files = files;
                        }
                        Err(_) => {
                            println!("Could not open {}", file.path);
                        }
                    }
                } else {
                    self.file_to_send = Some(file);
                }
            }
            Msg::ServerOpen(file) => {
                if file.is_dir {
                    self.current_server_path = file.path.clone();
                    return Task::perform(async move {
                        client::Client::fetch_files_from_server(&file.path).await.map_err(|e| e.to_string())
                    }, Msg::FilesReceived);
                } else {
                    println!("todo");
                }
            }
            Msg::CloseModal => {
                if !self.sending_file {
                    self.file_to_send = None;
                }
            },
            Msg::SendFile(file) => {
                self.sending_file = true;
                let destination = self.current_server_path.clone();
                return Task::perform(async move {
                    client::Client::send_file_to_server(&file, Some(destination)).await.map_err(|e| e.to_string())
                }, Msg::FileSent);
            },
            Msg::FileSent(result) => {
                self.sending_file = false;
                self.file_to_send = None;

                match result {
                    Ok(()) => return Task::done(Msg::ServerOpen(File {
                        path: self.current_server_path.clone(),
                        is_dir: true,
                        is_client: false,
                    })),
                    Err(e) => self.error_message = Some(e.to_string()),
                }
            }
            Msg::FilesReceived(result) => {
                match result {
                    Ok(files) => {
                        self.server_files = Some(files);
                    }
                    Err(e) => {
                        self.error_message = Some(e)
                    }
                }
            }
            Msg::CloseError => {
                self.error_message = None;
            }
            Msg::OpenActions(file) => {
                if file.is_client {
                    println!("actions for client");
                } else {
                    println!("actions for server");
                }
            }
            Msg::Print(text) => {
                println!("{}", text);
            }
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Msg> {
        responsive(|viewport| {
            let base_layout = self.get_base_layout(viewport);

            let error_modal = self.get_error_modal(viewport);
            match error_modal {
                Some(modal) => {
                    return stack![base_layout, modal].into()
                }
                _ => {}
            }

            let confirmation_modal = self.get_file_confirmation_modal(viewport);
            match confirmation_modal {
                Some(modal) => stack![base_layout, modal].into(),
                _ => base_layout.into(),
            }
        })
        .into()
    }

    fn get_base_layout(&self, size: Size) -> Row<'_, Msg> {
        let padding = 16.0;
        let peer_width = size.width / 2.0 - padding * 2.0;

        let server_section = self.get_server_section();

        row![
            column![
                peer_title("Seu computador"),
                scrollable(column(self.client_files.iter().map(|file| {
                    file_item(&file.path, file.is_dir, Msg::ClientOpen(file.clone()), Msg::OpenActions(file.clone()))
                })))
                .height(Length::Fill),
            ]
            .width(peer_width),
            server_section.width(peer_width),
        ]
        .spacing(8)
        .padding(Padding::new(padding))
    }

    fn get_server_section(&self) -> Column<'_, Msg> {
        match self.server_files.clone() {
            Some(files) => {
                column![
                    peer_title("Servidor"),
                    scrollable(column(files.iter().map(|file| {
                        file_item(&file.path, file.is_dir, Msg::ServerOpen(file.clone()), Msg::OpenActions(file.clone()))
                    })))
                ].into()
            }
            None => {
                column![
                    peer_title("Servidor"),
                    text_ellipsed("Nenhum arquivo encontrado").size(12),
                ]
                .spacing(16)
                .into()
            }
        }
    }

    fn get_error_modal(&self, size: Size) -> Option<Element<'_, Msg>> {
        match &self.error_message {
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
                                            primary_button("Ok", false).on_press(Msg::CloseError),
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
                                .width((size.width / 2.0).min(800.0)),
                            ),
                        ),
                    )
                    .on_press(Msg::CloseError),
                );
                Some(error_modal)
            }
            _ => None
        }
    }

    fn get_file_confirmation_modal(&self, size: Size) -> Option<Element<'_, Msg>> {
        match &self.file_to_send {
            Some(file) => {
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
                                    secondary_button("Cancelar", false).on_press(Msg::CloseModal),
                                    primary_button("Enviar", self.sending_file)
                                        .on_press_with(|| {
                                            if self.file_to_send.is_none() {
                                                return Msg::CloseModal;
                                            }
                                            Msg::SendFile(self.file_to_send.clone().unwrap())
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
                        .width((size.width / 2.0).min(800.0)),
                    )))
                    .on_press(Msg::CloseModal),
                );
                Some(confirmation_modal)
            },
            _ => None
        }
    }
}

fn main() -> iced::Result {
    iced::application(get_initial_state, App::update, App::view)
        .window(window::Settings {
            size: Size::new(1000.0, 700.0), // tamanho inicial
            min_size: Some(Size::new(600.0, 400.0)),
            ..window::Settings::default()
        })
        .run()
}

fn get_initial_state() -> (App, Task<Msg>) {
    let pwd = env::current_dir().unwrap();
    let files = client::Client::default()
        .get_files_from(pwd.as_path().to_string_lossy().as_ref())
        .unwrap();

    let state = App {
        client_files: files,
        current_server_path: "/".into(),
        server_files: None,
        file_to_send: None,
        sending_file: false,
        error_message: None,
    };

    let task = Task::done(Msg::ServerOpen(File { path: "/".into(), is_dir: true, is_client: false }));

    (state, task)
}
