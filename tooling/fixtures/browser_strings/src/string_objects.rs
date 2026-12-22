//! A string alone, in an option, a sequence, a tuple, a dictionary and a union, handed to the
//! platform, given by it, and handed to a callback of the program's, whose capacity the program
//! reads.

use rydshift::web::host::JsFunction;
use rydshift::web::sys::Global;

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "Element"))]
pub struct Element {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "EventTarget"))]
pub struct Target {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Labels {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "title"))]
    pub title: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "text"))]
    pub text: Option<String>,
}

#[cfg_attr(rydshift, rydshift_tool::web(union))]
pub enum Value {
    Number(f64),
    Text(String),
    Each(Vec<String>),
}

#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.log"))]
fn log(
    scope: &Global,
    owned: String,
    lent: &String,
    absent: Option<String>,
    each: Vec<String>,
    pair: (String, u32),
) {
    let _ = (scope, owned, lent, absent, each, pair);
}

#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.log"))]
fn log_labels(scope: &Global, labels: Labels, value: Value) {
    let _ = (scope, labels, value);
}

impl Element {
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttribute"))]
    pub fn attribute(&self, name: &str) -> Option<String> {
        let _ = name;
        match self.absent {}
    }
}

impl Target {
    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn callback(&self, closure: Box<dyn FnMut(Value, Option<String>) -> String>) -> JsFunction {
        let _ = closure;
        match self.absent {}
    }
}

pub fn hand(scope: &Global) -> usize {
    let text = String::with_capacity(16);
    log(
        scope,
        text.clone(),
        &text,
        Some(String::from("held")),
        vec![String::from("one"), String::from("two")],
        (String::from("pair"), 2),
    );
    log_labels(
        scope,
        Labels {
            title: String::from("title"),
            text: Some(String::from("text")),
        },
        Value::Text(String::from("value")),
    );
    text.capacity()
}

pub fn receive(element: &Element) -> usize {
    let id = element.id();
    let class = element.attribute("class").unwrap_or_default();
    id.capacity() + class.capacity()
}

pub fn observe(target: &Target) -> JsFunction {
    target.callback(Box::new(|value, name| {
        let mut shown = match value {
            Value::Number(number) => number.to_string(),
            Value::Text(text) => text,
            Value::Each(each) => each.join(" "),
        };
        shown.push_str(&name.unwrap_or_default());
        shown.shrink_to_fit();
        shown
    }))
}
