mod app;
mod models;
mod services;
mod ui;

use app::App;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("neon_dash=info")
        .init();
    
    tracing::info!("Starting neon-dash application");

    let mut app = App::new();
    
    if let Err(e) = app.run() {
        tracing::error!("Application error: {}", e);
        eprintln!("Error: {}", e);
    }
    
    tracing::info!("neon-dash application terminated");
}
