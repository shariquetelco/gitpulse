use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, time::Duration};
use anyhow::Result;
use clap::Parser;

mod app;
mod animation;
mod git_engine;
mod theme;
mod ui;

use app::App;

/// gitpulse — a living ASCII visualization of your Git repository
#[derive(Parser)]
#[command(
    name = "gitpulse",
    about = "⚡ Live ASCII visualization of Git repository activity",
    long_about = "gitpulse turns your terminal into a living ecosystem.\n\nCommits = falling particles · Branches = growing trees\nMerges = lightning · Conflicts = storms\n\nRun inside any git repository."
)]
struct Cli {
    /// Path to the git repository (defaults to current directory)
    #[arg(short, long, default_value = ".")]
    repo: String,

    /// Refresh interval in milliseconds (lower = faster)
    #[arg(short, long, default_value = "50")]
    interval: u64,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let mut app = App::new(&cli.repo)?;
    let result = run_app(&mut terminal, &mut app, Duration::from_millis(cli.interval));

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = &result {
        eprintln!("Error: {e}");
    }

    result
}

fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    tick_rate: Duration,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui::render(f, app))?;

        if event::poll(tick_rate)? {
            if let Event::Key(key) = event::read()? {
                match (key.code, key.modifiers) {
                    (KeyCode::Char('q'), _) | (KeyCode::Esc, _) => return Ok(()),
                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => return Ok(()),
                    (KeyCode::Char('r'), _) => {
                        let _ = app.refresh_git_data();
                    }
                    (KeyCode::Char('+') | KeyCode::Char('='), _) => app.increase_speed(),
                    (KeyCode::Char('-'), _) => app.decrease_speed(),
                    _ => {}
                }
            }
        }

        app.tick();
    }
}
