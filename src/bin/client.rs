use std::env;

use filetransfer_app::{
    Browseable, File, client::{
        client, components::{file_item, peer_title, primary_button, secondary_button, text_ellipsed},
    },
};
use iced::{
    Background, Border, Element, Font, Length, Padding, Size, Task, Theme, border::Radius, font::{Family, Weight}, widget::{
        Column, Row, center, column, container, mouse_area, opaque, responsive, row, scrollable, space, stack, text, text_input,
    }, window,
};

#[derive(Default)]
struct App {
    client_files: Vec<File>,
    server_files: Option<Vec<File>>,

    current_client_path: String,
    current_server_path: String,

    file_to_send: Option<File>,
    sending_file: bool,

    folder_name: String,
    creating_folder: bool,
    creating_folder_client: bool,
    
    error_message: Option<String>,

    mouse_x: f32,
    mouse_y: f32,

    actions_x: f32,
    actions_y: f32,
    actions_type: Option<ActionType>,
}

#[derive(Debug, Clone)]
enum ActionType {
    FileAction(File),
    DirectoryAction(File),
}

#[derive(Debug, Clone)]
enum Msg {
    HandleClickFile(File),
    CloseModal,
    SendFile(File),
    FileSent(Result<(), String>),
    CopyFile(String),
    RefreshResultClient(Result<(), String>),
    FilesReceived(Result<Vec<File>, String>),
    CloseError,
    OpenActions(ActionType),
    CloseActions,
    OnMove(f32, f32),
    FileDelete(File),
    OpenFolderCreation(bool),
    OnFolderInput(String),
    FolderCreate(String, bool),
}

impl App {
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::OnMove(x, y) => {
                self.mouse_x = x;
                self.mouse_y = y;
            }
            Msg::OnFolderInput(value) => {
                self.folder_name = value;
            }
            Msg::OpenFolderCreation(is_client) => {
                self.creating_folder = true;
                self.creating_folder_client = is_client;
                self.folder_name = "".to_string();
                return Task::done(Msg::CloseActions);
            }
            Msg::HandleClickFile(file) => {
                if file.is_client {
                    if file.is_dir {
                        let canonicalized = std::fs::canonicalize(file.path.clone())
                            .map(|p| p.as_path().to_string_lossy().into())
                            .unwrap_or_else(|_| file.path.clone());

                        match client::Client::default().get_files_from(&canonicalized) {
                            Ok(files) => {
                                self.client_files = files;
                                self.current_client_path = canonicalized;
                            }
                            Err(e) => {
                                self.error_message = Some(format!("Could not open {}. {}", file.path, e.to_string()));
                            }
                        };
                    } else {
                        self.file_to_send = Some(file);
                    }
                } else {
                    if file.is_dir {
                        let server_path = match file.path.strip_suffix("/..") {
                            Some(p) => p.rsplit_once('/').map_or("", |(parent, _)| parent).to_string(),
                            None => file.path.clone(),
                        };
                        self.current_server_path = server_path;
                        return Task::perform(async move {
                            client::Client::fetch_files_from_server(&file.path).await.map_err(|e| e.to_string())
                        }, Msg::FilesReceived);
                    } else {
                        return Task::done(Msg::CopyFile(file.path.clone()));
                    }
                }
                return Task::done(Msg::CloseActions);
            }
            Msg::CloseModal => {
                if !self.sending_file {
                    self.file_to_send = None;
                }

                self.creating_folder = false;
                self.folder_name = "".to_string();

                return Task::done(Msg::CloseActions);
            },
            Msg::SendFile(file) => {
                self.sending_file = true;
                let destination = self.current_server_path.clone();
                return Task::perform(async move {
                    client::Client::send_file_to_server(&file, Some(destination)).await.map_err(|e| e.to_string())
                }, Msg::FileSent);
            },
            Msg::FolderCreate(folder_name, is_client) => {
                self.folder_name = "".to_string();
                self.creating_folder = false;
                if is_client {
                    let client_path = self.current_client_path.clone();
                    return Task::perform(async move {
                        client::Client::create_folder_on_client(folder_name, client_path).map_err(|e| e.to_string())
                    }, Msg::RefreshResultClient);
                } else {
                    let destination = self.current_server_path.clone();
                    return Task::perform(async move {
                        client::Client::create_folder_on_server(folder_name, destination).await.map_err(|e| e.to_string())
                    }, Msg::FileSent);
                }
            }
            Msg::FileSent(result) => {
                self.sending_file = false;
                self.file_to_send = None;

                match result {
                    Ok(()) => return Task::done(Msg::HandleClickFile(File::from_dir(&self.current_server_path, false))),
                    Err(e) => self.error_message = Some(e.to_string()),
                }
            }
            Msg::FilesReceived(result) => {
                match result {
                    Ok(files) => {
                        self.server_files = Some(files);
                    }
                    Err(e) => {
                        self.error_message = Some(e);
                    }
                }
                return Task::done(Msg::CloseActions);
            }
            Msg::CloseError => {
                self.error_message = None;
                return Task::done(Msg::CloseActions);
            }
            Msg::OpenActions(action_type) => {
                self.actions_x = self.mouse_x.clone();
                self.actions_y = self.mouse_y.clone();
                self.actions_type = Some(action_type.clone());
            }
            Msg::CloseActions => {
                self.actions_type = None;
            }
            Msg::CopyFile(file_path) => {
                let client_path = self.current_client_path.clone();
                return Task::perform(async move {
                    client::Client::copy_file_from_server(&file_path, &client_path).await.map_err(|e| e.to_string())
                }, Msg::RefreshResultClient);
            }
            Msg::RefreshResultClient(result) => {
                match result {
                    Err(e) => {
                        self.error_message = Some(e);
                    }
                    Ok(_) => {
                        return Task::done(Msg::HandleClickFile(File::from_dir(&self.current_client_path, true)));
                    }
                };
            }
            Msg::FileDelete(file) => {
                if file.is_client {
                    return Task::perform(async move {
                        client::Client::delete_file_from_client(&file).await.map_err(|e| e.to_string())
                    }, Msg::RefreshResultClient);
                } else {
                    return Task::perform(async move {
                        client::Client::delete_file_from_server(&file).await.map_err(|e| e.to_string())
                    }, Msg::FileSent)
                }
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
                Some(modal) => {
                    return stack![base_layout, modal].into();
                },
                _ => {},
            }

            let folder_creation = self.get_folder_creation_modal(viewport);

            let actions = self.get_actions_container(viewport);

            mouse_area(stack![base_layout, actions, folder_creation])
                .on_press(Msg::CloseActions)
                .on_move(|pos| Msg::OnMove(pos.x, pos.y)).into()
        })
        .into()
    }

    fn get_base_layout(&self, size: Size) -> Row<'_, Msg> {
        let padding = 16.0;
        let peer_width = size.width / 2.0 - padding * 2.0;

        let server_section = self.get_server_section();

        row![
            opaque(
                mouse_area(
                    column![
                        peer_title("Seu computador"),
                        scrollable(column(self.client_files.iter().map(|file| {
                            file_item(&file.path, file.is_dir, Msg::HandleClickFile(file.clone()), Msg::OpenActions(ActionType::FileAction(file.clone())))
                        })))
                        .height(Length::Fill)
                    ]
                    .width(peer_width),
                )
                .on_press(Msg::CloseActions)
                .on_right_press(Msg::OpenActions(ActionType::DirectoryAction(File::from_dir(&self.current_client_path, true)))),
            ),
            opaque(
                mouse_area(
                    server_section.width(peer_width),
                )
                .on_press(Msg::CloseActions)
                .on_right_press(Msg::OpenActions(ActionType::DirectoryAction(File::from_dir(&self.current_server_path, false)))),
            ),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .spacing(8)
        .padding(Padding::new(padding))
    }

    fn get_server_section(&self) -> Column<'_, Msg> {
        match self.server_files.clone() {
            Some(files) => {
                column![
                    peer_title("Servidor"),
                    scrollable(column(files.iter().map(|file| {
                        file_item(&file.path, file.is_dir, Msg::HandleClickFile(file.clone()), Msg::OpenActions(ActionType::FileAction(file.clone())))
                    })))
                    .height(Length::Fill)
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

    fn get_folder_creation_modal(&self, size: Size) -> Option<Element<'_, Msg>> {
        if !self.creating_folder {
            return None;
        }

        let folder_modal = opaque(
            mouse_area(center(opaque(
                container(
                    column![
                        text_ellipsed("Digite o nome da pasta a ser criada"),
                        text_input("Nome da pasta", &self.folder_name).on_input(Msg::OnFolderInput),
                        row![
                            space::horizontal(),
                            secondary_button("Cancelar", false).on_press(Msg::CloseModal),
                            primary_button("Criar", self.sending_file)
                                .on_press_maybe(if self.folder_name.is_empty() {
                                    None
                                } else {
                                    Some(Msg::FolderCreate(self.folder_name.clone(), self.creating_folder_client))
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
        Some(folder_modal)
    }

    fn get_actions_container(&self, size: Size) -> Option<Element<'_, Msg>> {
        let mut height = 160.0;
        match &self.actions_type {
            None => None,
            Some(action_type) => {
                let content = match action_type {
                    ActionType::FileAction(file) => {
                        if file.is_pseudo {
                            return None
                        }

                        let main_action = if file.is_client { "Enviar" } else { "Copiar" };

                        let primary_action_button = if !file.is_dir {
                            Some(primary_button(main_action, false).width(Length::Fill).on_press(Msg::HandleClickFile(file.clone())))
                        } else {
                            height = 120.0;
                            None
                        };

                        column![
                            text_ellipsed(&file.path)
                                .ellipsis(text_ellipsed::Ellipsis::Start)
                                .font(Font{
                                    family: Family::Monospace,
                                    weight: Weight::Semibold,
                                    ..Default::default()
                                })
                                .size(12),
                            primary_action_button,
                            primary_button("Excluir", false).width(Length::Fill).on_press(Msg::FileDelete(file.clone())),
                            secondary_button("Fechar", false).width(Length::Fill).on_press(Msg::CloseActions),
                        ].spacing(8)
                    },
                    ActionType::DirectoryAction(file) => {
                        height = 120.0;
                        column![
                            text_ellipsed(&file.path)
                                .ellipsis(text_ellipsed::Ellipsis::Start)
                                .font(Font{
                                    family: Family::Monospace,
                                    weight: Weight::Semibold,
                                    ..Default::default()
                                })
                                .size(12),
                            primary_button("Criar Pasta", false).width(Length::Fill).on_press(Msg::OpenFolderCreation(file.is_client)),
                            secondary_button("Fechar", false).width(Length::Fill).on_press(Msg::CloseActions),
                        ].spacing(8)
                    }
                };

                let width = 200.0;

                let actions = opaque(
                    container(
                        content
                    )
                    .style(|theme: &Theme| container::Style {
                        background: Some(Background::Color(theme.extended_palette().background.weaker.color)),
                        border: Border {
                            radius: Radius::new(8),
                            ..Default::default()
                        },
                        ..Default::default()
                    })
                    .align_left(Length::Fixed(self.mouse_x))
                    .align_top(Length::Fixed(self.mouse_y))
                    .width(width)
                    .height(height)
                    .padding(16.0)
                );

                let top = self.actions_y.min(size.height - height);
                let left = self.actions_x.min(size.width - width);
                let c = container(actions)
                    .padding(Padding {
                        top,
                        left,
                        ..Default::default()
                    })
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into();
                
                return Some(c);
            }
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
    let current_path = pwd.as_path().to_string_lossy().to_string();
    let files = client::Client::default()
        .get_files_from(&current_path)
        .unwrap();

    let state = App {
        client_files: files,
        current_server_path: "/".into(),
        current_client_path: current_path,
        server_files: None,
        file_to_send: None,
        sending_file: false,
        error_message: None,
        mouse_x: 0.0,
        mouse_y: 0.0,
        actions_type: None,
        actions_x: 0.0,
        actions_y: 0.0,
        creating_folder: false,
        folder_name: "".to_string(),
        creating_folder_client: false,
    };

    let task = Task::done(Msg::HandleClickFile(File::from_dir("/", false)));

    (state, task)
}
