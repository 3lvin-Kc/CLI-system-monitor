use crate::ui::theme::Theme;
use ratatui::{
    layout::Rect,
    prelude::Stylize,
    style::Style,
    text::{Line, Span},
    widgets::Block,
    Frame,
};

pub fn render_header(f: &mut Frame, area: Rect, theme: &Theme) {
    use chrono::Local;
    
    let time = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    
    let title = Line::from(vec![
        Span::raw("[ "),
        Span::styled("NEONDASH", Style::default().bold()),
        Span::raw(" ]"),
    ])
    .alignment(ratatui::layout::Alignment::Center);
    
    let clock = Line::from(vec![
        Span::styled(&time, theme.text_secondary),
    ])
    .alignment(ratatui::layout::Alignment::Right);
    
    let block = Block::new()
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(theme.border_unfocused)
        .bg(theme.background);
    
    let inner = block.inner(area);
    f.render_widget(block, area);
    
    f.render_widget(title, Rect::new(inner.x, inner.y, inner.width / 2, 1));
    f.render_widget(clock, Rect::new(inner.x + inner.width / 2, inner.y, inner.width / 2, 1));
}
