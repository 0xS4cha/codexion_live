use crate::protocol::ServerMessage;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

pub type Frame = Arc<String>;

#[derive(Default)]
struct State {
    meta: Option<ServerMessage>,
    history: VecDeque<String>,
    eof: Option<ServerMessage>,
}

pub struct Hub {
    state: Mutex<State>,
    tx: broadcast::Sender<Frame>,
    max_history: usize,
}

impl Hub {
    pub fn new(max_history: usize) -> Arc<Self> {
        let (tx, _rx) = broadcast::channel(1024);
        Arc::new(Self {
            state: Mutex::new(State::default()),
            tx,
            max_history: max_history.max(1),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn broadcast(&self, message: &ServerMessage) {
        let _ = self.tx.send(Arc::new(message.to_json()));
    }

    pub fn set_meta(&self, meta: ServerMessage) {
        let mut state = self.lock();
        self.broadcast(&meta);
        state.meta = Some(meta);
    }

    pub fn push_lines(&self, lines: Vec<String>) {
        if lines.is_empty() {
            return;
        }
        let mut state = self.lock();
        for line in &lines {
            if state.history.len() >= self.max_history {
                state.history.pop_front();
            }
            state.history.push_back(line.clone());
        }
        self.broadcast(&ServerMessage::Lines { lines });
    }

    pub fn reset(&self) {
        let mut state = self.lock();
        state.history.clear();
        state.eof = None;
        self.broadcast(&ServerMessage::Reset);
    }

    pub fn finish(&self, code: Option<i32>, signal: Option<i32>) {
        let mut state = self.lock();
        let eof = ServerMessage::Eof { code, signal };
        self.broadcast(&eof);
        state.eof = Some(eof);
    }

    pub fn subscribe(&self) -> (Vec<Frame>, broadcast::Receiver<Frame>) {
        let state = self.lock();
        let rx = self.tx.subscribe();
        let mut snapshot = Vec::new();
        if let Some(meta) = &state.meta {
            snapshot.push(Arc::new(meta.to_json()));
        }
        if !state.history.is_empty() {
            let lines = state.history.iter().cloned().collect();
            snapshot.push(Arc::new(ServerMessage::Lines { lines }.to_json()));
        }
        if let Some(eof) = &state.eof {
            snapshot.push(Arc::new(eof.to_json()));
        }
        (snapshot, rx)
    }

    #[cfg(test)]
    pub fn history_len(&self) -> usize {
        self.lock().history.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[tokio::test]
    async fn snapshot_contains_meta_history_and_eof() {
        let hub = Hub::new(10);
        hub.set_meta(ServerMessage::Meta {
            version: "1".into(),
            command: None,
            exec: false,
        });
        hub.push_lines(lines(&["0 1 a", "1 1 b"]));
        hub.finish(Some(0), None);
        let (snapshot, _rx) = hub.subscribe();
        assert_eq!(snapshot.len(), 3);
        assert!(snapshot[0].contains("\"meta\""));
        assert_eq!(
            snapshot[1].as_str(),
            r#"{"type":"lines","lines":["0 1 a","1 1 b"]}"#
        );
        assert!(snapshot[2].contains("\"eof\""));
    }

    #[tokio::test]
    async fn history_is_bounded() {
        let hub = Hub::new(3);
        hub.push_lines(lines(&["1", "2", "3", "4", "5"]));
        assert_eq!(hub.history_len(), 3);
        let (snapshot, _rx) = hub.subscribe();
        assert_eq!(
            snapshot[0].as_str(),
            r#"{"type":"lines","lines":["3","4","5"]}"#
        );
    }

    #[tokio::test]
    async fn reset_clears_history_and_notifies() {
        let hub = Hub::new(10);
        let (_snap, mut rx) = hub.subscribe();
        hub.push_lines(lines(&["0 1 a"]));
        hub.finish(None, Some(11));
        hub.reset();
        assert_eq!(hub.history_len(), 0);
        assert!(rx.recv().await.unwrap().contains("lines"));
        assert!(rx.recv().await.unwrap().contains("eof"));
        assert_eq!(rx.recv().await.unwrap().as_str(), r#"{"type":"reset"}"#);
        let (snapshot, _rx) = hub.subscribe();
        assert!(snapshot.is_empty());
    }

    #[tokio::test]
    async fn subscriber_receives_only_new_lines() {
        let hub = Hub::new(10);
        hub.push_lines(lines(&["old"]));
        let (snapshot, mut rx) = hub.subscribe();
        hub.push_lines(lines(&["new"]));
        assert!(snapshot[0].contains("old"));
        let next = rx.recv().await.unwrap();
        assert!(next.contains("new") && !next.contains("old"));
    }
}
