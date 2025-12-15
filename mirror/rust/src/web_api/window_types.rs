#![allow(warnings)]

use super::dom::{Document, Element, EventTarget};
use super::events::Event;

#[derive(Debug, Clone)]
pub struct Window {
    pub event_target: EventTarget,
    pub document: Document,
    pub inner_width: f64,
    pub inner_height: f64,
    pub location: Location,
    pub navigator: Navigator,
    pub local_storage: Storage,
    pub session_storage: Storage,
    pub history: History,
}
impl Window {
    pub fn alert(&self, msg: &str) {
        println!("Alert: {}", msg);
    }
    pub fn confirm(&self, msg: &str) -> bool {
        println!("Confirm: {}", msg);
        false
    }
    pub fn prompt(&self, msg: &str, default: Option<&str>) -> Option<String> {
        println!("Prompt: {} ({:?})", msg, default);
        None
    }
    pub fn set_timeout(&self, handler: fn(), timeout: i32) -> i32 {
        1
    }
    pub fn clear_timeout(&self, id: i32) {}
    pub fn set_interval(&self, handler: fn(), timeout: i32) -> i32 {
        1
    }
    pub fn clear_interval(&self, id: i32) {}
    pub fn request_animation_frame(&self, callback: fn(f64)) -> i32 {
        1
    }
    pub fn cancel_animation_frame(&self, id: i32) {}
    pub fn fetch(&self, url: &str) {} // Simplified
}

#[derive(Debug, Clone, Default)]
pub struct Location {
    pub href: String,
    pub protocol: String,
    pub host: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub hash: String,
    pub origin: String,
}
impl Location {
    pub fn assign(&self, url: &str) {}
    pub fn replace(&self, url: &str) {}
    pub fn reload(&self) {}
}

#[derive(Debug, Clone, Default)]
pub struct Navigator {
    pub user_agent: String,
    pub language: String,
    pub on_line: bool,
}

#[derive(Debug, Clone, Default)]
pub struct History {
    pub length: i32,
}
impl History {
    pub fn back(&self) {}
    pub fn forward(&self) {}
    pub fn go(&self, delta: i32) {}
    pub fn push_state(&self, data: &str, title: &str, url: Option<&str>) {}
    pub fn replace_state(&self, data: &str, title: &str, url: Option<&str>) {}
}

#[derive(Debug, Clone, Default)]
pub struct Storage;
impl Storage {
    pub fn length(&self) -> i32 {
        0
    }
    pub fn key(&self, index: i32) -> Option<String> {
        None
    }
    pub fn get_item(&self, key: &str) -> Option<String> {
        None
    }
    pub fn set_item(&self, key: &str, value: &str) {}
    pub fn remove_item(&self, key: &str) {}
    pub fn clear(&self) {}
}
