use filetransfer_app::client::components::{file_item, peer_title};
use iced::{
    Element, Padding, Size,
    widget::{column, responsive, row, text},
    window,
};

#[derive(Default)]
struct State {}

#[derive(Debug, Clone)]
enum Msg {
    Abrir(String),
}

fn update(state: &mut State, msg: Msg) {
    match msg {
        Msg::Abrir(_path) => {
            println!("{_path}");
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
                file_item(
                    "teste",
                    "batata/teste1",
                    false,
                    Msg::Abrir("batata/teste1".into())
                )
            ]
            .width(peer_width),
            column![
                peer_title("Servidor"),
                file_item(
                    "teste",
                    "batata/teste",
                    true,
                    Msg::Abrir("batata/teste".into())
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
    iced::application(State::default, update, view)
        .window(window::Settings {
            size: Size::new(1000.0, 700.0), // tamanho inicial
            min_size: Some(Size::new(600.0, 400.0)),
            ..window::Settings::default()
        })
        .run()
}
