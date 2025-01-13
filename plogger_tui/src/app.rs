use plogger_db::{logbook::LogBook, markdown_log_repo::FileLogRepository};
use std::rc::Rc;

pub enum CurrentScreen {
    Main,
    CreateLog,
    EditLog,
}

pub enum CurrentlyEditing {
    Key,
    Value,
}

pub struct App {
    pub logbook: Rc<LogBook<String, FileLogRepository>>,
    pub current_screen: CurrentScreen,
    pub main: Main,
}

impl App {
    pub fn new(logbook: LogBook<String, FileLogRepository>) -> App {
        let logbook = Rc::new(logbook);
        App {
            current_screen: CurrentScreen::Main,
            main: Main::new(Rc::clone(&logbook)),
            logbook,
        }
    }
}

pub struct Main {
    selected_log: Option<usize>,
    logbook: Rc<LogBook<String, FileLogRepository>>,
}

impl Main {
    pub fn new(logbook: Rc<LogBook<String, FileLogRepository>>) -> Main {
        Main {
            selected_log: None,
            logbook,
        }
    }

    pub fn select_next(&mut self) {
        self.selected_log = match self.selected_log {
            Some(selected) => Some(selected + 1),
            None => Some(0),
        };
    }

    pub fn select_prev(&mut self) {
        self.selected_log = match self.selected_log {
            Some(selected) if selected > 0 => Some(selected - 1),
            _ => Some(0),
        };
    }
}
