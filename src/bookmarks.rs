use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark { pub name: String, pub path: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem { pub path: String }

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkStore {
    pub bookmarks: Vec<Bookmark>,
    pub history: VecDeque<HistoryItem>,
    pub max_history: usize,
}

impl BookmarkStore {
    pub fn add_bookmark(&mut self, name: String, path: String) { self.bookmarks.push(Bookmark { name, path }); }
    pub fn add_history(&mut self, path: String) {
        self.history.push_front(HistoryItem { path });
        while self.history.len() > self.max_history { self.history.pop_back(); }
    }
    pub fn save_to_file(&self, path: &str) -> std::io::Result<()> {
        let s = serde_json::to_string_pretty(self).unwrap();
        std::fs::write(path, s)
    }
    pub fn load_from_file(path: &str) -> std::io::Result<Self> {
        let s = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&s).unwrap())
    }
}

