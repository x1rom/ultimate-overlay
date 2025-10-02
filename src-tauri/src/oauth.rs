use std::{sync::Mutex, thread};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tiny_http::{Response, Server};

use crate::{AuthToken, Login};

const CLIENT_SECRET: &str = "b6d2bc4846457e4f5e4fb9bb1d4ad8959f2df55de18192221b05cd434d58efbe";

#[derive(Deserialize, Serialize)]
struct TokenRequest {
    grant_type: String,
    client_secret: String,
    code: String,
    scope: String,
    client_id: i32,
    redirect_uri: String,
}

pub fn start_oauth_server(app_handle: &AppHandle) {
    let handle = app_handle.clone();

    thread::spawn(move || {
        let server = Server::http("127.0.0.1:12821").unwrap();
        println!("OAuth service listening on Port 12821");

        for request in server.incoming_requests() {
            let url = request.url().to_string();
            if url.starts_with("/oauth") {
                println!("test");
                let _ = request.respond(
                    Response::from_string("You can close this window now").with_status_code(200),
                );
                println!("test");
                let code = url.split("=").last().unwrap();
                let token_request = TokenRequest {
                    grant_type: "authorization_code".to_string(),
                    client_secret: CLIENT_SECRET.to_string(),
                    code: code.to_string(),
                    scope: "user.identity".to_string(),
                    client_id: 305,
                    redirect_uri: "http://127.0.0.1:12821/oauth".to_string(),
                };
                let response: AuthToken = reqwest::blocking::Client::new()
                    .post("https://api.start.gg/oauth/access_token")
                    .json(&token_request)
                    .send()
                    .unwrap()
                    .json()
                    .unwrap();
                let state = handle.state::<Mutex<Login>>();
                let mut state = state.lock().unwrap();
                *state = Login::LoggedIn {
                    auth_token: response,
                };
                handle.emit("login", "").unwrap();
            } else {
                let _ = request.respond(Response::from_string("Not found").with_status_code(404));
            }
        }
    });
}