use iced::{
    Alignment, Element, Length, Padding,
    widget::{button, center_x, column, responsive, row, text, text_input},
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
        let width = (viewport.width * 0.9).min(600.0);

        center_x(
            column![
                center_x(text("Adicione um TODO!")).padding(Padding::ZERO.bottom(4)),
                text("Nome"),
                text_input("", ""),
                text("Descrição"),
                text_input("", ""),
            ]
            .spacing(4.0)
            .width(Length::Fixed(width)),
        )
        .padding(Padding::new(16.0))
        .into()
    })
    .into()
}

fn main() -> iced::Result {
    iced::run(update, view)
}
