use crate::models::{AppState, Panel};
use crate::ui::theme::Theme;
use crate::ui::utils::{format_bytes, format_percent};
use ratatui::{
    layout::Rect,
    prelude::Stylize,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Gauge, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, state: &AppState, theme: &Theme) {
    let is_focused = state.focused_panel == Panel::Memory;
    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border_unfocused
    };

    let gauge_color = theme.status_color(state.memory.usage_percent);

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(gauge_color).bg(theme.border_unfocused))
        .label(format_percent(state.memory.usage_percent))
        .ratio((state.memory.usage_percent as f64 / 100.0).min(1.0));

    let content = vec![
        Line::from(vec![
            Span::styled("Used: ", theme.text_secondary),
            Span::styled(format_bytes(state.memory.used), theme.text_primary),
        ]),
        Line::from(vec![
            Span::styled("Free: ", theme.text_secondary),
            Span::styled(format_bytes(state.memory.free), theme.status_ok),
        ]),
        Line::from(vec![
            Span::styled("Total: ", theme.text_secondary),
            Span::raw(format_bytes(state.memory.total)),
        ]),
    ];

    let block = Block::new()
        .title(Panel::Memory.title())
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(border_color)
        .bg(theme.panel_background);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let gauge_area = Rect::new(inner.x + 1, inner.y + 1, inner.width - 2, 3);
    f.render_widget(gauge, gauge_area);

    let text_area = Rect::new(
        inner.x + 1,
        inner.y + 5,
        inner.width - 2,
        inner.height.saturating_sub(6),
    );
    let paragraph = Paragraph::new(content)
        .block(Block::new().bg(theme.panel_background));
    f.render_widget(paragraph, text_area);
}
