

use axum::{
    extract::{
        Query, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
};

use tokio::sync::mpsc;
use tracing::{debug, info};

use crate::{
    model::{
        dto::ws::{WSAuth, WSMessage},
        extension::current_user::CurrentUser,
        state::ws_state::WSManager,
    },
    util::crypto::{jwt::JWTClient},
};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(auth): Query<WSAuth>,
    State(ws_manager): State<WSManager>,
    State(jwt_client): State<JWTClient>,
) -> impl IntoResponse {
    let user: CurrentUser = jwt_client.decode(auth.token).await.unwrap();
    ws.on_upgrade(move |socket| handle_socket(user, socket, ws_manager))
}

async fn handle_socket(user: CurrentUser, mut socket: WebSocket, mut ws_manager: WSManager) {
    let (tx, mut rx) = mpsc::channel::<WSMessage>(128);
    ws_manager.register(user.session_id.clone(), tx).await;
    
    info!("WS connection: [{}]({})", user.user_id, user.session_id);
    debug!("WS created: {:#?}", ws_manager.count().await);

    loop {
        tokio::select! {
            res = socket.recv() => {
                if let Some(Ok(msg)) = res {
                    match msg {
                        Message::Text(text) => {
                            
                        }
                        Message::Binary(bin) => {}
                        Message::Close(_) => {
                            ws_manager.unregister(user.session_id.as_str()).await;
                            debug!("WS closed: {:#?}", ws_manager.count().await);
                            break;
                        }
                        _ => {}
                    }
                } else {
                    ws_manager.unregister(user.session_id.as_str()).await;
                    debug!("WS err: {:#?}", ws_manager.count().await);
                    break;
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
