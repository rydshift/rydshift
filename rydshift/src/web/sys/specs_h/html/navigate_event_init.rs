// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `NavigateEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct NavigateEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "navigationType"))]
    pub navigation_type: Option<NavigationType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "destination"))]
    pub destination: NavigationDestination,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "canIntercept"))]
    pub can_intercept: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "userInitiated"))]
    pub user_initiated: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hashChange"))]
    pub hash_change: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: AbortSignal,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "formData"))]
    pub form_data: Option<Option<FormData>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "downloadRequest"))]
    pub download_request: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "info"))]
    pub info: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hasUAVisualTransition"))]
    pub has_ua_visual_transition: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sourceElement"))]
    pub source_element: Option<Option<Element>>,
}

/// The dictionary `NavigationInterceptOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationInterceptOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "precommitHandler"))]
    pub precommit_handler: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "handler"))]
    pub handler: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "focusReset"))]
    pub focus_reset: Option<NavigationFocusReset>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "scroll"))]
    pub scroll: Option<NavigationScrollBehavior>,
}

/// The dictionary `NavigationCurrentEntryChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct NavigationCurrentEntryChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "navigationType"))]
    pub navigation_type: Option<Option<NavigationType>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "from"))]
    pub from: NavigationHistoryEntry,
}

/// The dictionary `PopStateEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PopStateEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "state"))]
    pub state: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hasUAVisualTransition"))]
    pub has_ua_visual_transition: Option<bool>,
}

/// The dictionary `HashChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct HashChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "oldURL"))]
    pub old_url: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "newURL"))]
    pub new_url: Option<String>,
}

/// The dictionary `PageSwapEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PageSwapEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "activation"))]
    pub activation: Option<Option<NavigationActivation>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "viewTransition"))]
    pub view_transition: Option<Option<ViewTransition>>,
}

/// The dictionary `PageRevealEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PageRevealEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "viewTransition"))]
    pub view_transition: Option<Option<ViewTransition>>,
}

/// The dictionary `PageTransitionEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PageTransitionEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "persisted"))]
    pub persisted: Option<bool>,
}

/// The dictionary `ErrorEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ErrorEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "message"))]
    pub message: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "filename"))]
    pub filename: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "lineno"))]
    pub lineno: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colno"))]
    pub colno: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: Option<JsValue>,
}

/// The dictionary `PromiseRejectionEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PromiseRejectionEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "promise"))]
    pub promise: JsValue,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "reason"))]
    pub reason: Option<JsValue>,
}

/// The enumeration `DOMParserSupportedType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DomParserSupportedType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "text/html"))]
    TextHtml,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "text/xml"))]
    TextXml,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "application/xml"))]
    ApplicationXml,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "application/xhtml+xml"))]
    ApplicationXhtmlXml,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "image/svg+xml"))]
    ImageSvgXml,
}
