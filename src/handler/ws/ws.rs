use std::sync::Arc;

use axum::{
    extract::{
        Query, State, WebSocketUpgrade, ws::{Message, WebSocket},
    }, response::IntoResponse,
};
use rand::random;
use tokio::sync::mpsc;

use crate::{model::{dto::ws::{WSAuth, WSMessage}, extension::current_user::CurrentUser, state::ws_state::WSManager}, util::crypto::jwt::JWTClient};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(auth): Query<WSAuth>,
    State(ws_manager): State<WSManager>,
    State(jwt_client): State<Arc<JWTClient>>,
) -> impl IntoResponse {
    let user: CurrentUser = jwt_client.decode(auth.token).await.unwrap();
    ws.on_upgrade(move |socket| handle_socket(socket, ws_manager))
}

async fn handle_socket(mut socket: WebSocket, mut ws_manager: WSManager) {
    let (tx, mut rx) = mpsc::channel::<WSMessage>(128);
    let session_id = 

    ws_manager.register("abc".to_string(), tx).await;


    loop {
        tokio::select! {
            Some(Ok(msg)) = socket.recv() => {
                match msg {
                    Message::Text(text) => {
                        if socket.send(Message::Text("Hello".into())).await.is_err() {
                            break;
                        }
                    }
                    Message::Binary(bin) => {}
                    Message::Close(_) => {
                        ws_manager.unregister("abc").await;
                    }
                    _ => {}
                }
            }

            Some(server_msg) = rx.recv() => {
                if let Ok(json) = serde_json::to_string(&server_msg) {
                    if socket.send(Message::Text(json.into())).await.is_err() {
                        break;
                    }
                }
           }
        }
    }
}
