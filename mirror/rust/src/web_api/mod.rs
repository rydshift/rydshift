pub mod css;
pub mod dom;
pub mod events;
pub mod html;
pub mod window;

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
}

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
