use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{Manager, State};

use crate::{api_interface::{api_get_current_user, api_search_tournaments}, oauth::start_oauth_server, queries::{Tournament, User}};
pub mod api_interface;
pub mod oauth;
pub mod queries;

fn get_auth_token(state: State<'_, Mutex<Login>>) -> Result<String, ()> {
    let login = state.lock().unwrap();
    match &*login {
        Login::NotLoggedIn => Err(()),
        Login::LoggedIn { auth_token } => Ok(auth_token.access_token.clone()),
    }
}

#[tauri::command]
async fn search_tournament(name: String) -> Result<Vec<Tournament>, String> {
    let res = api_search_tournaments(name).await;
    match res {
        Ok(tournaments) => Ok(tournaments),
        Err(e) => Err(e.to_string())
    }
}

#[tauri::command]
fn logout(state: State<'_, Mutex<Login>>) {
    let mut login = state.lock().unwrap();
    *login = Login::NotLoggedIn;
}

#[tauri::command]
async fn get_current_user(state: State<'_, Mutex<Login>>) -> Result<User, String> {
    let token = match get_auth_token(state) {
        Ok(t) => t,
        Err(_) => return Err("Not logged in".to_string()),
    };
    match api_get_current_user(token).await {
        Ok(u) => Ok(u),
        Err(e) => Err(e.to_string()),
    }
}

#[derive(Default, Clone)]
pub enum Login {
    #[default]
    NotLoggedIn,
    LoggedIn {
        auth_token: AuthToken,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AuthToken {
    access_token: String,
    token_type: String,
    expires_in: u32,
    refresh_token: String,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(Login::default()))
        .setup(|app| {
            start_oauth_server(app.app_handle());
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![search_tournament, get_current_user, logout])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
