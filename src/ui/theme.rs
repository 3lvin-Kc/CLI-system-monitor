use ratatui::style::Color;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub background: Color,
    pub panel_background: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub border_focused: Color,
    pub border_unfocused: Color,
    pub status_ok: Color,
    pub status_warning: Color,
    pub status_critical: Color,
}

impl Theme {
    pub fn clean() -> Self {
        Self {
            background: Color::Black,
            panel_background: Color::Rgb(26, 26, 26),
            text_primary: Color::White,
            text_secondary: Color::Gray,
            border_focused: Color::White,
            border_unfocused: Color::Rgb(68, 68, 68),
            status_ok: Color::Green,
            status_warning: Color::White,
            status_critical: Color::Red,
        }
    }

    pub fn status_color(&self, percent: f32) -> Color {
        if percent >= 90.0 {
            self.status_critical
        } else if percent >= 75.0 {
            self.status_warning
        } else {
            self.status_ok
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::clean()
    }
}
