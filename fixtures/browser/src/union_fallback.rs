//! A union the platform gives, told apart as WebIDL's conversion of a value to a union does:
//! the nullable member, the interfaces, the buffer, the sequence, the dictionary as the object
//! left over, then each primitive by `typeof`.

use std::cell::RefCell;
use std::rc::Rc;

use rydshift::web::host::JsFunction;
use rydshift::web::sys::{Blob, Element};

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "EventTarget"))]
pub struct Target {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Payload {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: String,
}

#[cfg_attr(rydshift, rydshift_tool::web(union))]
pub enum Value {
    Dictionary(Payload),
    Primitive(bool),
    Number(f64),
    Text(String),
    Nullable(Option<Blob>),
    Sequence(Vec<String>),
    Bytes(Vec<u8>),
    Interface(Element),
}

impl Target {
    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn callback(&self, closure: Box<dyn FnMut(Value)>) -> JsFunction {
        let _ = closure;
        match self.absent {}
    }
}

pub fn observe(target: &Target, seen: Rc<RefCell<Vec<String>>>) -> JsFunction {
    target.callback(Box::new(move |value| seen.borrow_mut().push(show(value))))
}

fn show(value: Value) -> String {
    match value {
        Value::Dictionary(payload) => format!("dictionary {}", payload.label),
        Value::Primitive(primitive) => format!("primitive {primitive}"),
        Value::Number(number) => format!("number {number}"),
        Value::Text(text) => format!("text {text}"),
        Value::Nullable(blob) => format!("nullable {}", blob.map_or(0, |blob| blob.size())),
        Value::Sequence(sequence) => format!("sequence {}", sequence.join(" ")),
        Value::Bytes(bytes) => format!("bytes {}", bytes.len()),
        Value::Interface(element) => format!("interface {}", element.tag_name()),
    }
}
