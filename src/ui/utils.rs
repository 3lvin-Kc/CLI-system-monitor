pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes >= TB {
        format!("{:.2} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

pub fn format_bytes_per_sec(bytes: f64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    if bytes >= GB {
        format!("{:.2} GB/s", bytes / GB)
    } else if bytes >= MB {
        format!("{:.2} MB/s", bytes / MB)
    } else if bytes >= KB {
        format!("{:.2} KB/s", bytes / KB)
    } else {
        format!("{:.0} B/s", bytes)
    }
}

pub fn format_uptime(uptime_secs: u64) -> String {
    let days = uptime_secs / 86400;
    let hours = (uptime_secs % 86400) / 3600;
    let minutes = (uptime_secs % 3600) / 60;

    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

pub fn format_percent(percent: f32) -> String {
    format!("{:.1}%", percent)
}

pub fn format_percent_int(percent: f32) -> String {
    format!("{}%", percent as u32)
}

/// Generate a simple horizontal ASCII bar
pub fn ascii_bar(percent: f64, width: usize) -> String {
    let filled = ((percent / 100.0 * width as f64) as usize).min(width);
    let empty = width - filled;
    
    let filled_part = "█".repeat(filled);
    let empty_part = "░".repeat(empty);
    
    format!("{}{}", filled_part, empty_part)
}

/// Generate a compact single-line ASCII spark
pub fn ascii_spark(history: &[f64], max_value: f64, width: usize) -> String {
    if history.is_empty() || max_value <= 0.0 {
        return " ".repeat(width);
    }

    let chars = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let num_points = width.min(history.len());
    let step = history.len() / num_points.max(1);
    
    let mut result = String::with_capacity(width);
    
    for i in 0..num_points {
        let idx = (i * step).min(history.len() - 1);
        let value = history[idx];
        let ratio = (value / max_value).min(1.0);
        let char_idx = ((ratio * (chars.len() - 1) as f64)) as usize;
        result.push(chars[char_idx]);
    }
    
    result
}
