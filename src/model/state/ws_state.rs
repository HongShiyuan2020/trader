use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use tokio::sync::mpsc;

use crate::model::dto::ws::WSMessage;

#[derive(Debug, Default, Clone)]
pub struct WSManager {
    sessions: Arc<RwLock<HashMap<String, mpsc::Sender<WSMessage>>>>,
}

impl WSManager {
    pub async fn register(&mut self, id: String, tx: mpsc::Sender<WSMessage>) {
        self.sessions.write().unwrap().insert(id, tx);
    }

    pub async fn unregister(&mut self, id: &str) {
        self.sessions.write().unwrap().remove(id);
    }

    pub async fn send(&self, id: &str, msg: WSMessage) -> bool {
        let tx = self.sessions.read().unwrap().get(id).cloned();
        match tx {
            Some(tx) => tx.send(msg).await.is_ok(),
            None => false,
        }
    }

    pub async fn count(&self) -> usize {
        self.sessions.read().unwrap().len()
    }
}
