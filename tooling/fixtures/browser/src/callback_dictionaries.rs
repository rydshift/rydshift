//! Dictionary values the platform hands a Rust callback: each member converted before Rust runs,
//! and a function member made a Rust closure whose calls convert the other way.

use std::cell::RefCell;
use std::rc::Rc;

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "EventTarget"))]
pub struct Target {
    absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(function))]
pub struct JsFunction {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Point {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "x"))]
    pub x: f64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
}

#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
pub struct Handlers {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: Option<Box<dyn FnMut(String) -> char>>,
}

impl Target {
    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn callback(&self, closure: Box<dyn FnMut(Point)>) -> JsFunction {
        let _ = closure;
        match self.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn handlers(&self, closure: Box<dyn FnMut(Handlers)>) -> JsFunction {
        let _ = closure;
        match self.absent {}
    }
}

pub fn observe(target: &Target, seen: Rc<RefCell<Vec<String>>>) -> JsFunction {
    target.callback(Box::new(move |point| {
        seen.borrow_mut()
            .push(format!("{} {:?}", point.x, point.label));
    }))
}

pub fn format(target: &Target, seen: Rc<RefCell<Vec<char>>>) -> JsFunction {
    target.handlers(Box::new(move |handlers| {
        if let Some(mut format) = handlers.format {
            seen.borrow_mut().push(format(String::from("value")));
        }
    }))
}
