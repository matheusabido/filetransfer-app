use std::env;

use filetransfer_app::{
    Browseable, File,
    client::{
        browser,
        components::{file_item, peer_title},
    },
};
use iced::{
    Element, Length, Padding, Size,
    widget::{column, responsive, row, scrollable},
    window,
};

#[derive(Default)]
struct State {
    client_files: Vec<File>,
}

#[derive(Debug, Clone)]
enum Msg {
    ClientOpen(File),
    ServerOpen(File),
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
                println!("File: {}", file.path.display());
            }
        }
        Msg::ServerOpen(file) => {
            println!("{}", file.path.display());
        }
    }
}

fn view(state: &State) -> Element<'_, Msg> {
    responsive(|viewport| {
        let padding = 16.0;
        let peer_width = viewport.width / 2.0 - padding * 2.0;

        row![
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
        .padding(Padding::new(padding))
        .into()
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
    }
}
