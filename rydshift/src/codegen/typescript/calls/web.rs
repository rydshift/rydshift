//! The browser's own API: each function the `mirror` crate declares is the JavaScript it
//! stands for.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::javascript::{ArrayMember, JavaScriptGlobal};
use crate::ir::std_item::web::WebFunction;

/// A global the browser provides.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WebGlobal {
    Console,
    Document,
    Window,
}

impl WebGlobal {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Console => "console",
            Self::Document => "document",
            Self::Window => "window",
        }
    }
}

/// What a mirrored function is in JavaScript.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WebShape {
    /// A method of the global, called with the same arguments.
    Method,
    /// A property of the global, read.
    Property,
    /// A method returning a live collection, which Rust sees as a `Vec`.
    Collection,
}

const fn web_member(function: WebFunction) -> (WebGlobal, &'static str, WebShape) {
    match function {
        WebFunction::ConsoleLog => (WebGlobal::Console, "log", WebShape::Method),
        WebFunction::ConsoleError => (WebGlobal::Console, "error", WebShape::Method),
        WebFunction::ConsoleWarn => (WebGlobal::Console, "warn", WebShape::Method),
        WebFunction::ConsoleInfo => (WebGlobal::Console, "info", WebShape::Method),
        WebFunction::ConsoleDebug => (WebGlobal::Console, "debug", WebShape::Method),
        WebFunction::ConsoleTrace => (WebGlobal::Console, "trace", WebShape::Method),
        WebFunction::ConsoleClear => (WebGlobal::Console, "clear", WebShape::Method),
        WebFunction::ConsoleCount => (WebGlobal::Console, "count", WebShape::Method),
        WebFunction::DocumentGetElementById => {
            (WebGlobal::Document, "getElementById", WebShape::Method)
        }
        WebFunction::DocumentQuerySelector => {
            (WebGlobal::Document, "querySelector", WebShape::Method)
        }
        WebFunction::DocumentCreateElement => {
            (WebGlobal::Document, "createElement", WebShape::Method)
        }
        WebFunction::DocumentCreateTextNode => {
            (WebGlobal::Document, "createTextNode", WebShape::Method)
        }
        WebFunction::DocumentQuerySelectorAll => (
            WebGlobal::Document,
            "querySelectorAll",
            WebShape::Collection,
        ),
        WebFunction::DocumentGetElementsByTagName => (
            WebGlobal::Document,
            "getElementsByTagName",
            WebShape::Collection,
        ),
        WebFunction::DocumentGetElementsByClassName => (
            WebGlobal::Document,
            "getElementsByClassName",
            WebShape::Collection,
        ),
        WebFunction::WindowAlert => (WebGlobal::Window, "alert", WebShape::Method),
        WebFunction::WindowConfirm => (WebGlobal::Window, "confirm", WebShape::Method),
        WebFunction::WindowPrompt => (WebGlobal::Window, "prompt", WebShape::Method),
        WebFunction::WindowSetTimeout => (WebGlobal::Window, "setTimeout", WebShape::Method),
        WebFunction::WindowClearTimeout => (WebGlobal::Window, "clearTimeout", WebShape::Method),
        WebFunction::WindowSetInterval => (WebGlobal::Window, "setInterval", WebShape::Method),
        WebFunction::WindowClearInterval => (WebGlobal::Window, "clearInterval", WebShape::Method),
        WebFunction::WindowRequestAnimationFrame => {
            (WebGlobal::Window, "requestAnimationFrame", WebShape::Method)
        }
        WebFunction::WindowCancelAnimationFrame => {
            (WebGlobal::Window, "cancelAnimationFrame", WebShape::Method)
        }
        WebFunction::WindowScrollTo => (WebGlobal::Window, "scrollTo", WebShape::Method),
        WebFunction::WindowScrollBy => (WebGlobal::Window, "scrollBy", WebShape::Method),
        WebFunction::WindowInnerWidth => (WebGlobal::Window, "innerWidth", WebShape::Property),
        WebFunction::WindowInnerHeight => (WebGlobal::Window, "innerHeight", WebShape::Property),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn web_call(
        &self,
        function: WebFunction,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (global, member, shape) = web_member(function);
        let target = js.member(js.ident(global.as_str()), member);
        match shape {
            WebShape::Method => js.call(target, values),
            WebShape::Property => target,
            WebShape::Collection => js.call(
                js.path(&[JavaScriptGlobal::Array.as_str(), ArrayMember::From.as_str()]),
                [js.call(target, values)],
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{WebGlobal, WebShape, web_member};
    use crate::ir::std_item::web::WebFunction;

    #[test]
    fn a_function_is_a_member_of_its_global() {
        assert_eq!(
            web_member(WebFunction::DocumentGetElementById),
            (WebGlobal::Document, "getElementById", WebShape::Method)
        );
    }

    #[test]
    fn tells_properties_and_collections_from_methods() {
        assert_eq!(
            web_member(WebFunction::WindowInnerWidth).2,
            WebShape::Property
        );
        assert_eq!(
            web_member(WebFunction::DocumentQuerySelectorAll).2,
            WebShape::Collection
        );
    }
}
