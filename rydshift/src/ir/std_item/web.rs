//! The browser's own API, as the `mirror` crate declares it in Rust under `web_api`. A back
//! end for a platform that has it turns each function into the call it stands for.

/// The module of the companion crate that mirrors the browser API.
const WEB_API: &str = "mirror::web_api::";

/// Whether the item at `path` mirrors the browser API: the platform provides it, whatever crate
/// declares it.
pub fn is_host_item(path: &str) -> bool {
    path.starts_with(WEB_API)
}

/// The name of the host type a `web_api` type mirrors, which is the type's own name.
pub fn host_type(path: &str) -> Option<&str> {
    path.strip_prefix(WEB_API)?.rsplit("::").next()
}

parsed_items! {
    /// A function of a global the browser provides.
    pub enum WebFunction {
        ConsoleLog = "mirror::web_api::console::log",
        ConsoleError = "mirror::web_api::console::error",
        ConsoleWarn = "mirror::web_api::console::warn",
        ConsoleInfo = "mirror::web_api::console::info",
        ConsoleDebug = "mirror::web_api::console::debug",
        ConsoleTrace = "mirror::web_api::console::trace",
        ConsoleClear = "mirror::web_api::console::clear",
        ConsoleCount = "mirror::web_api::console::count",
        DocumentGetElementById = "mirror::web_api::document::get_element_by_id",
        DocumentQuerySelector = "mirror::web_api::document::query_selector",
        DocumentCreateElement = "mirror::web_api::document::create_element",
        DocumentCreateTextNode = "mirror::web_api::document::create_text_node",
        DocumentQuerySelectorAll = "mirror::web_api::document::query_selector_all",
        DocumentGetElementsByTagName = "mirror::web_api::document::get_elements_by_tag_name",
        DocumentGetElementsByClassName = "mirror::web_api::document::get_elements_by_class_name",
        WindowAlert = "mirror::web_api::window::alert",
        WindowConfirm = "mirror::web_api::window::confirm",
        WindowPrompt = "mirror::web_api::window::prompt",
        WindowSetTimeout = "mirror::web_api::window::set_timeout",
        WindowClearTimeout = "mirror::web_api::window::clear_timeout",
        WindowSetInterval = "mirror::web_api::window::set_interval",
        WindowClearInterval = "mirror::web_api::window::clear_interval",
        WindowRequestAnimationFrame = "mirror::web_api::window::request_animation_frame",
        WindowCancelAnimationFrame = "mirror::web_api::window::cancel_animation_frame",
        WindowScrollTo = "mirror::web_api::window::scroll_to",
        WindowScrollBy = "mirror::web_api::window::scroll_by",
        WindowInnerWidth = "mirror::web_api::window::inner_width",
        WindowInnerHeight = "mirror::web_api::window::inner_height",
    }
}

#[cfg(test)]
mod tests {
    use super::{WebFunction, host_type};

    #[test]
    fn parses_a_function_of_a_global() {
        assert_eq!(
            WebFunction::parse("mirror::web_api::document::get_element_by_id"),
            Some(WebFunction::DocumentGetElementById)
        );
        assert_eq!(WebFunction::parse("mirror::web_api::console::table"), None);
        assert_eq!(
            WebFunction::parse("mirror::web_api::navigator::user_agent"),
            None
        );
    }

    #[test]
    fn a_mirrored_type_is_named_as_the_host_names_it() {
        assert_eq!(host_type("mirror::web_api::dom::Element"), Some("Element"));
        assert_eq!(host_type("alloc::vec::Vec"), None);
    }
}
