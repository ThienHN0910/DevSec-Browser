use std::{collections::HashMap, sync::Mutex};

pub struct AppState {
    pub encrypted_vault: Mutex<HashMap<String, String>>,
    pub blocked_domains: Mutex<Vec<String>>,
    pub http_history: Mutex<Vec<crate::domain::entities::HttpRecord>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            encrypted_vault: Mutex::new(HashMap::new()),
            blocked_domains: Mutex::new(vec![
                "doubleclick.net".to_string(),
                "googlesyndication.com".to_string(),
                "facebook.net".to_string(),
                "ads.twitter.com".to_string(),
            ]),
            http_history: Mutex::new(Vec::new()),
        }
    }
}
