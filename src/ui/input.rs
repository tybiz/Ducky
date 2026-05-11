use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::{Block, BorderType, Borders};

pub fn render(frame: &mut Frame, chunk: &Rect) {
    //Defining
    let input = Block::default().title("Input")
        .borders(Borders::ALL).border_type(BorderType::Rounded);
    
    //Rendering
    frame.render_widget(input, *chunk);
}