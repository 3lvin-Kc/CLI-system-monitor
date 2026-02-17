use crate::models::{AppState, Panel};
use crate::ui::theme::Theme;
use crate::ui::utils::{format_bytes, format_bytes_per_sec, ascii_spark};
use ratatui::{
    layout::Rect,
    prelude::Stylize,
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, state: &AppState, theme: &Theme) {
    let is_focused = state.focused_panel == Panel::Network;
    let border_color = if is_focused {
        theme.border_focused
    } else {
        theme.border_unfocused
    };

    let mut content = vec![
        Line::from(vec![
            Span::styled("Received: ", theme.text_secondary),
            Span::styled(format_bytes(state.network.total_received), theme.status_ok),
        ]),
        Line::from(vec![
            Span::styled("Sent: ", theme.text_secondary),
            Span::styled(format_bytes(state.network.total_transmitted), theme.text_primary),
        ]),
        Line::from(vec![]),
        Line::from(vec![
            Span::styled("--- Speed ---", theme.text_secondary),
        ]),
        Line::from(vec![
            Span::styled("Down: ", theme.text_secondary),
            Span::styled(format_bytes_per_sec(state.network.receive_speed), theme.status_ok),
        ]),
        Line::from(vec![
            Span::styled("Up: ", theme.text_secondary),
            Span::styled(format_bytes_per_sec(state.network.transmit_speed), theme.text_primary),
        ]),
        Line::from(vec![]),
        Line::from(vec![
            Span::styled("--- Top Processes ---", theme.text_secondary),
        ]),
    ];

    for proc in state.processes.iter().take(5) {
        let mem_mb = proc.memory_usage / 1024 / 1024;
        content.push(Line::from(vec![
            Span::raw("  "),
            Span::raw(truncate(&proc.name, 15)),
            Span::raw(" "),
            Span::styled(format!("{:>4.0}%", proc.cpu_usage), theme.text_primary),
            Span::raw(" "),
            Span::styled(format!("{:>5}MB", mem_mb), theme.text_secondary),
        ]));
    }

    let block = Block::new()
        .title(Panel::Network.title())
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(border_color)
        .bg(theme.panel_background);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let text_area = Rect::new(
        inner.x + 1,
        inner.y + 1,
        inner.width - 2,
        14,
    );
    let paragraph = Paragraph::new(content)
        .block(Block::new().bg(theme.panel_background));
    f.render_widget(paragraph, text_area);

    // ASCII sparklines for network at bottom
    let spark_y = inner.y + inner.height.saturating_sub(2);
    let spark_w = (inner.width - 2).saturating_sub(4) as usize;
    let max_net = 1_000_000.0_f64;
    
    // RX sparkline
    let rx_spark = ascii_spark(&state.network.receive_history, max_net, spark_w);
    let rx_line = format!("RX: {}", rx_spark);
    let rx_area = Rect::new(inner.x + 1, spark_y, inner.width - 2, 1);
    f.render_widget(Paragraph::new(rx_line.clone()).style(theme.text_primary), rx_area);
    
    // TX sparkline - put on next line if there's space
    if inner.height > 3 {
        let tx_spark = ascii_spark(&state.network.transmit_history, max_net, spark_w);
        let tx_line = format!("TX: {}", tx_spark);
        let tx_area = Rect::new(inner.x + 1, spark_y + 1, inner.width - 2, 1);
        f.render_widget(Paragraph::new(tx_line).style(theme.text_primary), tx_area);
    }
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}
