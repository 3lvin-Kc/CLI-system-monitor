use crate::models::{AppState, Panel};
use crate::ui::theme::Theme;
use crate::ui::utils::{format_bytes, format_bytes_per_sec, format_percent, ascii_spark};
use ratatui::{
    layout::Rect,
    prelude::Stylize,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Gauge, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, state: &AppState, theme: &Theme) {
    let is_focused = state.focused_panel == Panel::Disk;
    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border_unfocused
    };

    let block = Block::new()
        .title(Panel::Disk.title())
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(border_color)
        .bg(theme.panel_background);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut content: Vec<Line> = Vec::new();

    if state.disks.is_empty() {
        content.push(Line::from(vec![
            Span::styled("No disks found", theme.text_secondary),
        ]));
    } else {
        let disk = &state.disks[0];
        let gauge_color = theme.status_color(disk.usage_percent);

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(gauge_color).bg(theme.border_unfocused))
            .label(format_percent(disk.usage_percent))
            .ratio((disk.usage_percent as f64 / 100.0).min(1.0));

        let gauge_area = Rect::new(inner.x + 1, inner.y + 1, inner.width - 2, 3);
        f.render_widget(gauge, gauge_area);

        content.push(Line::from(vec![
            Span::styled(&disk.mount_point, theme.text_primary),
        ]));
        content.push(Line::from(vec![
            Span::styled("Used: ", theme.text_secondary),
            Span::raw(format!("{} / {}", format_bytes(disk.used), format_bytes(disk.total))),
        ]));
        content.push(Line::from(vec![
            Span::styled("Avail: ", theme.text_secondary),
            Span::styled(format_bytes(disk.available), theme.status_ok),
        ]));
    }

    content.push(Line::from(vec![]));
    content.push(Line::from(vec![
        Span::styled("--- I/O ---", theme.text_secondary),
    ]));

    content.push(Line::from(vec![
        Span::styled("Read: ", theme.text_secondary),
        Span::styled(format_bytes_per_sec(state.disk_io.read_speed), theme.status_ok),
    ]));

    content.push(Line::from(vec![
        Span::styled("Write: ", theme.text_secondary),
        Span::styled(format_bytes_per_sec(state.disk_io.write_speed), theme.text_primary),
    ]));

    // ASCII sparklines for disk I/O
    let spark_w = (inner.width - 2).saturating_sub(2) as usize;
    let max_io = 10_000_000.0_f64;
    
    // Read sparkline
    let read_spark = ascii_spark(&state.disk_io.read_history, max_io, spark_w);
    let read_area = Rect::new(inner.x + 1, inner.y + 14, inner.width - 2, 1);
    f.render_widget(Paragraph::new(read_spark).style(theme.status_ok), read_area);
    
    // Write sparkline  
    let write_spark = ascii_spark(&state.disk_io.write_history, max_io, spark_w);
    let write_area = Rect::new(inner.x + 1, inner.y + 15, inner.width - 2, 1);
    f.render_widget(Paragraph::new(write_spark).style(theme.text_primary), write_area);

    let text_area = Rect::new(
        inner.x + 1,
        inner.y + 5,
        inner.width - 2,
        8,
    );
    let paragraph = Paragraph::new(content)
        .block(Block::new().bg(theme.panel_background));
    f.render_widget(paragraph, text_area);
}
