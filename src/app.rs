use crate::models::AppState;
use crate::services::SystemService;
use crate::ui::Theme;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, time::Duration};
use std::time::Instant;

pub struct App {
    state: AppState,
    system_service: SystemService,
    theme: Theme,
    last_refresh: Instant,
}

impl App {
    pub fn new() -> Self {
        let mut system_service = SystemService::new();
        let mut state = AppState::default();
        
        system_service.collect(&mut state);

        Self {
            state,
            system_service,
            theme: Theme::clean(),
            last_refresh: Instant::now(),
        }
    }

    pub fn run(&mut self) -> io::Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;
        
        let tick_rate = Duration::from_millis(100);
        let refresh_rate = Duration::from_secs(2);

        loop {
            terminal.draw(|f| {
                crate::ui::render(f, f.area(), &self.state, &self.theme);
            })?;

            if event::poll(tick_rate)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Char('q') => break,
                            KeyCode::Char('r') => {
                                self.system_service.collect(&mut self.state);
                            }
                            KeyCode::Char('h') => {
                                self.state.show_help = !self.state.show_help;
                            }
                            KeyCode::Tab => {
                                self.state.focused_panel = self.state.focused_panel.next();
                            }
                            KeyCode::BackTab => {
                                self.state.focused_panel = self.state.focused_panel.prev();
                            }
                            KeyCode::Down | KeyCode::Right => {
                                self.state.focused_panel = self.state.focused_panel.next();
                            }
                            KeyCode::Up | KeyCode::Left => {
                                self.state.focused_panel = self.state.focused_panel.prev();
                            }
                            _ => {}
                        }
                    }
                }
            }

            if self.last_refresh.elapsed() >= refresh_rate {
                self.system_service.collect(&mut self.state);
                self.last_refresh = Instant::now();
            }
        }

        disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen,
        )?;
        terminal.show_cursor()?;
        
        Ok(())
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
