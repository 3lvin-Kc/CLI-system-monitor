use crate::models::{AppState, Panel};
use crate::ui::theme::Theme;
use crate::ui::utils::{format_percent, ascii_spark};
use ratatui::{
    layout::Rect,
    prelude::Stylize,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Gauge, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, state: &AppState, theme: &Theme) {
    let is_focused = state.focused_panel == Panel::Cpu;
    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border_unfocused
    };

    let gauge_color = theme.status_color(state.cpu.overall_usage);

    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(gauge_color).bg(theme.border_unfocused))
        .label(format_percent(state.cpu.overall_usage))
        .ratio((state.cpu.overall_usage as f64 / 100.0).min(1.0));

    let history_f64: Vec<f64> = state.cpu.history.iter().map(|&x| x as f64).collect();

    let block = Block::new()
        .title(Panel::Cpu.title())
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(border_color)
        .bg(theme.panel_background);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let gauge_area = Rect::new(inner.x + 1, inner.y + 1, inner.width - 2, 3);
    f.render_widget(gauge, gauge_area);

    // ASCII sparkline for CPU history
    let spark = ascii_spark(&history_f64, 100.0, (inner.width - 2) as usize);
    let spark_area = Rect::new(inner.x + 1, inner.y + 5, inner.width - 2, 1);
    f.render_widget(Paragraph::new(spark).style(theme.text_primary), spark_area);

    let cores_area = Rect::new(
        inner.x + 1,
        inner.y + 10,
        inner.width - 2,
        inner.height.saturating_sub(11),
    );

    let mut core_lines: Vec<Line> = Vec::new();
    for (i, &usage) in state.cpu.per_core_usage.iter().take(8).enumerate() {
        let color = theme.status_color(usage);
        core_lines.push(Line::from(vec![
            Span::styled(format!("Core {}: ", i), theme.text_secondary),
            Span::styled(format_percent(usage), color),
        ]));
    }

    if core_lines.is_empty() {
        core_lines.push(Line::from(vec![
            Span::styled("No cores detected", theme.text_secondary),
        ]));
    }

    let paragraph = Paragraph::new(core_lines)
        .block(Block::new().bg(theme.panel_background));
    f.render_widget(paragraph, cores_area);
}
