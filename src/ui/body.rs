use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::prelude::{Color, Style};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};

pub fn render(frame: &mut Frame, chunk: &Rect) {
    //Defining
    let body = Block::default()
        .title("Ducky").title_style(Style::default().fg(Color::Yellow))
        .borders(Borders::ALL).border_type(BorderType::Rounded);
    let inner = body.inner(frame.area());
    
    //Rendering
    frame.render_widget(body, *chunk);
    frame.render_widget(Paragraph::new("hello world"), inner);
}