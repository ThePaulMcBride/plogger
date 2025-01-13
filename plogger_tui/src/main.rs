use crate::{
    app::{App, CurrentScreen},
    ui::ui,
};
use plogger_db::{log::LogBuilder, logbook::LogBook, markdown_log_repo::FileLogRepository};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    crossterm::{
        event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    },
    Terminal,
};
use std::{error::Error, fs, io};
use time::Duration;

mod app;
mod ui;

fn main() -> Result<(), Box<dyn Error>> {
    // setup terminal
    enable_raw_mode()?;
    let mut stderr = io::stderr(); // This is a special case. Normally using stdout is fine
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stderr);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let logbook_dir = String::from("./data");

    if let Err(e) = fs::create_dir_all(&logbook_dir) {
        eprintln!("Error creating directory: {e}");
    }

    let logbook = LogBook::new(FileLogRepository::new(logbook_dir));
    let mut app = App::new(logbook);
    let res = run_app(&mut terminal, &mut app);

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{err:?}");
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Release {
                // Skip events that are not KeyEventKind::Press
                continue;
            }
            match app.current_screen {
                CurrentScreen::Main => match key.code {
                    KeyCode::Char('a') => {
                        app.current_screen = CurrentScreen::CreateLog;
                    }
                    KeyCode::Char('q') => {
                        return Ok(());
                    }
                    _ => {}
                },
                CurrentScreen::CreateLog => match key.code {
                    KeyCode::Char('a') => {
                        let log_builder = LogBuilder::new();

                        let now = time::OffsetDateTime::now_utc();
                        let today = now.date();

                        let log = log_builder
                            .date(today)
                            .aircraft_type("Skyranger Swift")
                            .aircraft_identifier("G-CEZE")
                            .departure_airport("KJFK")
                            .pic_time(Duration::hours(1))
                            .build();

                        app.logbook.save_log(today.to_string(), log).unwrap();
                    }
                    KeyCode::Esc => {
                        app.current_screen = CurrentScreen::Main;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }
}
