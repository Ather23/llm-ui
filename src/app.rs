use crossterm::event::{KeyEvent, KeyCode};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::widgets::{Block, Borders, Paragraph, Widget};
use ratatui::{DefaultTerminal};
use std::io;
use std::sync::mpsc::{self, Receiver, Sender};

pub struct App {
    pub exit: bool,
    pub send_event_tx: Sender<Event>,
    pub chat_history: Vec<String>,
    pub new_message: String,
}

pub enum Event {
    Input(crossterm::event::KeyEvent),
    AssistantMessage(String),
}

pub enum Message {
    UserMessge(String),
}

impl App {
    pub fn new(send_event_tx: Sender<Event>) -> Self {
        Self {
            exit: false,
            send_event_tx,
            chat_history: Vec::new(),
            new_message: String::new(),
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal, rx: Receiver<Event>) -> io::Result<()> {
        while !self.exit {
            if let Ok(event) = rx.try_recv() {
                match event {
                    Event::Input(key_event) => self.handle_input(&key_event),
                    Event::AssistantMessage(message) => {
                        self.chat_history.push(message.clone());
                        self.new_message = message.clone();
                    }
                    _ => {}
                }
            }

            terminal.draw(|f| {
                f.render_widget(&*self, f.area());
            })?;
        }

        Ok(())
    }

    fn handle_input(&mut self, key_event: &KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit = true,
            _ => {}
        }
    }

    pub fn handle_input_events(&self, tx: mpsc::Sender<Event>) {
    loop {
        match crossterm::event::read().unwrap() {
            crossterm::event::Event::Key(key_event) => tx.send(Event::Input(key_event)).unwrap(),
            _ => {}
        }
    }
}

}

// fn handle_input_events(tx: mpsc::Sender<Event>) {
//     loop {
//         match crossterm::event::read().unwrap() {
//             crossterm::event::Event::Key(key_event) => tx.send(Event::Input(key_event)).unwrap(),
//             _ => {}
//         }
//     }
// }

impl Widget for &App {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let block = Block::default().title("Agent").borders(Borders::ALL);
        let chunk = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        let para = Paragraph::new("Test").block(block);

        para.render(chunk[0], buf);
    }
}
