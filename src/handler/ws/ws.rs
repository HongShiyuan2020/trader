use axum::{extract::{WebSocketUpgrade, ws::{Message, WebSocket}}, response::IntoResponse};

pub async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {    
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.recv().await {
        match msg {
            Message::Text(text) => {
                if socket.send(Message::Text("Hello".into())).await.is_err() {
                    break;
                }
            }
            Message::Binary(bin) => {
            }
            Message::Close(_) => {
            }
            _ => {}
        }
    }
}
