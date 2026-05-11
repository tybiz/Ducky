use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};

mod input;
mod body;

pub fn render(frame: &mut Frame) {
    //Layout
    let chunks = Layout::vertical([
        Constraint::Fill(1),    // body
        Constraint::Length(5),  // input
    ]).split(frame.area());

    //Rendering
    body::render(frame, &chunks[0]);
    input::render(frame, &chunks[1]);
}