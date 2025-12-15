pub mod css;
pub mod dom;
pub mod events;
pub mod html;
pub mod window_types;

pub type DOMString = String;
pub type Any = String; // Placeholder for 'any'

// Other globals
#[derive(Debug, Clone, Default)]
pub struct MessageChannel;
#[derive(Debug, Clone, Default)]
pub struct MessagePort;
#[derive(Debug, Clone, Default)]
pub struct WorkletGlobalScope;
#[derive(Debug, Clone, Default)]
pub struct UserActivation;
#[derive(Debug, Clone, Default)]
pub struct PageRevealEvent;
#[derive(Debug, Clone, Default)]
pub struct PageSwapEvent;
#[derive(Debug, Clone, Default)]
pub struct Plugin;
#[derive(Debug, Clone, Default)]
pub struct PluginArray;

// =============================================================================
// JavaScript Global Objects as Modules
// These modules mirror JavaScript globals and transpile to direct JS calls:
//   document::get_element_by_id("x") -> document.getElementById("x")
//   window::alert("hi") -> window.alert("hi")
//   console::log("msg") -> console.log("msg")
// =============================================================================

/// The `document` global - mirrors JavaScript's document object
pub mod document {
    use super::dom::Element;

    pub fn get_element_by_id(id: &str) -> Option<Element> {
        let _ = id;
        None
    }

    pub fn query_selector(selector: &str) -> Option<Element> {
        let _ = selector;
        None
    }

    pub fn query_selector_all(selector: &str) -> Vec<Element> {
        let _ = selector;
        vec![]
    }

    pub fn create_element(tag_name: &str) -> Element {
        use super::dom::{DOMTokenList, EventTarget, Node};
        let _ = tag_name;
        Element {
            node: Node {
                event_target: EventTarget,
                node_name: String::new(),
                node_type: 1,
                node_value: None,
                parent_node: None,
                child_nodes: vec![],
                first_child: None,
                last_child: None,
                previous_sibling: None,
                next_sibling: None,
                text_content: None,
            },
            id: String::new(),
            class_name: String::new(),
            class_list: DOMTokenList,
            tag_name: String::new(),
            inner_html: String::new(),
            outer_html: String::new(),
        }
    }

    pub fn create_text_node(data: &str) -> super::dom::Node {
        use super::dom::{EventTarget, Node};
        let _ = data;
        Node {
            event_target: EventTarget,
            node_name: String::new(),
            node_type: 3,
            node_value: None,
            parent_node: None,
            child_nodes: vec![],
            first_child: None,
            last_child: None,
            previous_sibling: None,
            next_sibling: None,
            text_content: None,
        }
    }

    pub fn get_elements_by_tag_name(name: &str) -> Vec<Element> {
        let _ = name;
        vec![]
    }

    pub fn get_elements_by_class_name(name: &str) -> Vec<Element> {
        let _ = name;
        vec![]
    }
}

/// The `window` global - mirrors JavaScript's window object
pub mod window {
    pub fn alert(message: &str) {
        println!("Alert: {}", message);
    }

    pub fn confirm(message: &str) -> bool {
        let _ = message;
        false
    }

    pub fn prompt(message: &str, default: &str) -> Option<String> {
        let _ = (message, default);
        None
    }

    pub fn set_timeout<F: FnOnce()>(handler: F, timeout: i32) -> i32 {
        let _ = (handler, timeout);
        0
    }

    pub fn clear_timeout(id: i32) {
        let _ = id;
    }

    pub fn set_interval<F: Fn()>(handler: F, timeout: i32) -> i32 {
        let _ = (handler, timeout);
        0
    }

    pub fn clear_interval(id: i32) {
        let _ = id;
    }

    pub fn request_animation_frame<F: FnOnce(f64)>(callback: F) -> i32 {
        let _ = callback;
        0
    }

    pub fn cancel_animation_frame(id: i32) {
        let _ = id;
    }

    pub fn scroll_to(x: f64, y: f64) {
        let _ = (x, y);
    }

    pub fn scroll_by(x: f64, y: f64) {
        let _ = (x, y);
    }

    pub fn inner_width() -> f64 {
        0.0
    }

    pub fn inner_height() -> f64 {
        0.0
    }
}

/// The `console` global - mirrors JavaScript's console object
pub mod console {
    pub fn log(msg: &str) {
        println!("{}", msg);
    }

    pub fn error(msg: &str) {
        eprintln!("{}", msg);
    }

    pub fn warn(msg: &str) {
        println!("WARN: {}", msg);
    }

    pub fn info(msg: &str) {
        println!("INFO: {}", msg);
    }

    pub fn debug(msg: &str) {
        println!("DEBUG: {}", msg);
    }

    pub fn trace(msg: &str) {
        println!("TRACE: {}", msg);
    }

    pub fn clear() {}

    pub fn count(label: &str) {
        let _ = label;
    }

    pub fn count_reset(label: &str) {
        let _ = label;
    }

    pub fn group(label: &str) {
        let _ = label;
    }

    pub fn group_collapsed(label: &str) {
        let _ = label;
    }

    pub fn group_end() {}

    pub fn time(label: &str) {
        let _ = label;
    }

    pub fn time_end(label: &str) {
        let _ = label;
    }

    pub fn time_log(label: &str) {
        let _ = label;
    }
}

/// The `localStorage` global - mirrors JavaScript's localStorage
pub mod local_storage {
    pub fn get_item(key: &str) -> Option<String> {
        let _ = key;
        None
    }

    pub fn set_item(key: &str, value: &str) {
        let _ = (key, value);
    }

    pub fn remove_item(key: &str) {
        let _ = key;
    }

    pub fn clear() {}

    pub fn key(index: u32) -> Option<String> {
        let _ = index;
        None
    }

    pub fn length() -> u32 {
        0
    }
}

/// The `sessionStorage` global - mirrors JavaScript's sessionStorage
pub mod session_storage {
    pub fn get_item(key: &str) -> Option<String> {
        let _ = key;
        None
    }

    pub fn set_item(key: &str, value: &str) {
        let _ = (key, value);
    }

    pub fn remove_item(key: &str) {
        let _ = key;
    }

    pub fn clear() {}

    pub fn key(index: u32) -> Option<String> {
        let _ = index;
        None
    }

    pub fn length() -> u32 {
        0
    }
}

// =============================================================================
// JavaScript Built-in Objects
// =============================================================================

pub struct JsDate;
impl JsDate {
    pub fn now() -> f64 {
        0.0
    }
}

pub struct JsMath;
impl JsMath {
    pub fn random() -> f64 {
        0.0
    }
}

pub struct JsJSON;
impl JsJSON {
    pub fn parse(s: &str) -> Option<String> {
        Some(s.to_string())
    }
    pub fn stringify(v: &str) -> String {
        v.to_string()
    }
}
