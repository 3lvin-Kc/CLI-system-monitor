use crate::models::AppState;
pub use crate::ui::theme::Theme;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Stylize,
    style::Style,
    text::{Line, Span},
    widgets::Block,
    Frame,
};

pub mod components;
pub mod theme;
pub mod utils;

pub use theme::Theme as AppTheme;

pub fn render(f: &mut Frame, area: Rect, state: &AppState, theme: &Theme) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    components::header::render_header(f, chunks[0], theme);

    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
        ])
        .split(chunks[1]);

    components::system::render(f, main_chunks[0], state, theme);
    components::cpu::render(f, main_chunks[1], state, theme);
    components::memory::render(f, main_chunks[2], state, theme);
    components::disk::render(f, main_chunks[3], state, theme);
    components::network::render(f, main_chunks[4], state, theme);

    render_footer(f, chunks[2], theme);

    if state.show_help {
        render_help_overlay(f, area, theme);
    }
}

fn render_footer(f: &mut Frame, area: Rect, theme: &Theme) {
    let shortcuts = Line::from(vec![
        Span::styled("[Tab] ", theme.text_primary),
        Span::styled("Next ", theme.text_secondary),
        Span::styled("[Arrows] ", theme.text_primary),
        Span::styled("Nav ", theme.text_secondary),
        Span::styled("[R] ", theme.text_primary),
        Span::styled("Refresh ", theme.text_secondary),
        Span::styled("[H] ", theme.text_primary),
        Span::styled("Help ", theme.text_secondary),
        Span::styled("[Q] ", Style::default().bold()),
        Span::styled("Quit ", theme.text_secondary),
    ])
    .alignment(ratatui::layout::Alignment::Center);

    let block = Block::new()
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(theme.border_unfocused)
        .bg(theme.background);

    let inner = block.inner(area);
    f.render_widget(block, area);
    f.render_widget(shortcuts, inner);
}

fn render_help_overlay(f: &mut Frame, area: Rect, theme: &Theme) {
    let width = 45;
    let height = 18;
    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 2;

    let help_area = Rect::new(x, y, width, height);

    let content = vec![
        Line::from(vec![
            Span::styled(" NEONDASH HELP ", Style::default().bold()),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Tab / Shift+Tab", theme.text_primary),
            Span::raw(" - Next/Prev"),
        ]),
        Line::from(vec![
            Span::styled("Arrow Keys", theme.text_primary),
            Span::raw("   - Navigate"),
        ]),
        Line::from(vec![
            Span::styled("R", theme.text_primary),
            Span::raw("             - Refresh"),
        ]),
        Line::from(vec![
            Span::styled("H", theme.text_primary),
            Span::raw("             - Help"),
        ]),
        Line::from(vec![
            Span::styled("Q", theme.text_primary),
            Span::raw("             - Quit"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Auto-refresh: ", theme.text_secondary),
            Span::raw("2 seconds"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Press H to close", theme.status_ok),
        ]),
    ];

    let block = Block::new()
        .title(" HELP ")
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(theme.border_focused)
        .bg(theme.panel_background);

    let paragraph = ratatui::widgets::Paragraph::new(content)
        .block(block)
        .alignment(ratatui::layout::Alignment::Center);

    f.render_widget(paragraph, help_area);
}
