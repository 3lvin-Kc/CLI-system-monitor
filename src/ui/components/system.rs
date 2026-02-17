use crate::models::{AppState, Panel};
use crate::ui::theme::Theme;
use crate::ui::utils::format_uptime;
use ratatui::{
    layout::Rect,
    prelude::Stylize,
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, state: &AppState, theme: &Theme) {
    let is_focused = state.focused_panel == Panel::System;
    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border_unfocused
    };

    let content = vec![
        Line::from(vec![
            Span::styled("OS: ", theme.text_secondary),
            Span::raw(&state.system.os_name),
        ]),
        Line::from(vec![
            Span::styled("Host: ", theme.text_secondary),
            Span::raw(&state.system.hostname),
        ]),
        Line::from(vec![
            Span::styled("Kernel: ", theme.text_secondary),
            Span::raw(&state.system.kernel_version),
        ]),
        Line::from(vec![
            Span::styled("Uptime: ", theme.text_secondary),
            Span::styled(format_uptime(state.system.uptime), theme.status_ok),
        ]),
        Line::from(vec![]),
        Line::from(vec![
            Span::styled("CPU: ", theme.text_secondary),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::raw(&state.system.cpu_brand),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(
                format!("Cores: {}", state.system.cpu_count),
                theme.text_primary,
            ),
        ]),
    ];

    let block = Block::new()
        .title(Panel::System.title())
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(border_color)
        .bg(theme.panel_background);

    let paragraph = Paragraph::new(content).block(block);
    f.render_widget(paragraph, area);
}
