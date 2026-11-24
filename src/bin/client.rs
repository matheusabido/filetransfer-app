use filetransfer_app::client::components::{file_item, peer_title};
use iced::{
    Element, Padding,
    widget::{column, responsive, row, text},
};

#[derive(Default, Clone, Debug)]
struct TodoItem {
    name: String,
    description: String,
}

#[derive(Default)]
struct State {
    items: Vec<TodoItem>,
}

#[derive(Debug, Clone)]
enum Msg {
    Adicionar(TodoItem),
    Remover(usize),
}

fn update(state: &mut State, msg: Msg) {
    match msg {
        Msg::Adicionar(item) => state.items.push(item),
        Msg::Remover(index) => {
            if index < state.items.len() {
                state.items.remove(index);
            }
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
                file_item("teste", "batata/teste", false)
            ]
            .width(peer_width),
            column![
                peer_title("Servidor"),
                file_item("teste", "batata/teste", true)
            ]
            .width(peer_width),
        ]
        .padding(Padding::new(padding))
        .into()
    })
    .into()
}

fn main() -> iced::Result {
    iced::run(update, view)
}
