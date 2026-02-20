mod app;

use app::*;
use async_trait::async_trait;
use llm_cli::agent_core::{AgentCore, EventListener, Session, ToolCall};
use llm_cli::persistence::LocalPersistence;
use llm_cli::LlmCore;
use std::sync::mpsc;
use tokio::{self, io};

const LLM_ROOT_DIR: &str = "/home/alif/llm";
#[tokio::main]
async fn main() -> io::Result<()> {
    println!("Hello, world!");
    let mut terminal = ratatui::init();

    let (send_event, recieve_event) = mpsc::channel::<Event>();
    let app_send_events = send_event.clone();

    let session = Session::new();
    let persistence = LocalPersistence::new(LLM_ROOT_DIR, &session.id, true);
    let message_events = MessageEvents::new(send_event.clone());
    let event_listeners: Vec<Box<dyn EventListener>> = vec![Box::new(message_events)];
    let mut agent: AgentCore<LlmCore, LocalPersistence> = AgentCore::new(LlmCore::new(), persistence, event_listeners).await;

    let llm_events: mpsc::Sender<Event> = send_event.clone();
    tokio::spawn(async move {
        let _ = llm_response(llm_events);
    });

    tokio::spawn(handle_input_events(send_event.clone()));

    let mut app = App::new(app_send_events);
    let app_result = app.run(&mut terminal, recieve_event);



    ratatui::restore();

    app_result
}

async fn handle_input_events(tx: mpsc::Sender<Event>) {
    loop {
        if crossterm::event::poll(std::time::Duration::from_millis(100)).unwrap() {
            if let crossterm::event::Event::Key(key) = crossterm::event::read().unwrap() {
                let _ = tx.send(Event::Input(key));
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}


async fn llm_response(_tx_sender: mpsc::Sender<Event>) -> String {
    todo!()
}

struct MessageEvents {
    tx_sender: mpsc::Sender<Event>,
}
impl MessageEvents {
    pub fn new(tx_sender: mpsc::Sender<Event>) -> Self {
        Self { tx_sender }
    }
}

#[async_trait]
impl EventListener for MessageEvents {
    async fn on_assistant_message(&self, text: &str) {
        let _ = self
            .tx_sender
            .send(Event::AssistantMessage(text.to_string()));
    }

    async fn on_stream_end(&self) {
        todo!()
    }

    async fn on_tool_call(&self, _tool_call: &ToolCall) {
        todo!()
    }

    async fn on_user_message(&self, _text: &str) {
        todo!()
    }

    async fn on_stream_start(&self) {
        todo!()
    }
}
