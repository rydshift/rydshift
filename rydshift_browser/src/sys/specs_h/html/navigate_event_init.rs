// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `NavigateEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct NavigateEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "navigationType"))]
    pub navigation_type: Option<NavigationType>,
    #[cfg_attr(rydshift, rydshift::host(member = "destination"))]
    pub destination: NavigationDestination,
    #[cfg_attr(rydshift, rydshift::host(member = "canIntercept"))]
    pub can_intercept: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "userInitiated"))]
    pub user_initiated: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "hashChange"))]
    pub hash_change: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: AbortSignal,
    #[cfg_attr(rydshift, rydshift::host(member = "formData"))]
    pub form_data: Option<Option<FormData>>,
    #[cfg_attr(rydshift, rydshift::host(member = "downloadRequest"))]
    pub download_request: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "info"))]
    pub info: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "hasUAVisualTransition"))]
    pub has_ua_visual_transition: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "sourceElement"))]
    pub source_element: Option<Option<Element>>,
}

/// The dictionary `NavigationInterceptOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct NavigationInterceptOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "precommitHandler"))]
    pub precommit_handler: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift::host(member = "handler"))]
    pub handler: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift::host(member = "focusReset"))]
    pub focus_reset: Option<NavigationFocusReset>,
    #[cfg_attr(rydshift, rydshift::host(member = "scroll"))]
    pub scroll: Option<NavigationScrollBehavior>,
}

/// The dictionary `NavigationCurrentEntryChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct NavigationCurrentEntryChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "navigationType"))]
    pub navigation_type: Option<Option<NavigationType>>,
    #[cfg_attr(rydshift, rydshift::host(member = "from"))]
    pub from: NavigationHistoryEntry,
}

/// The dictionary `PopStateEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PopStateEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "state"))]
    pub state: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "hasUAVisualTransition"))]
    pub has_ua_visual_transition: Option<bool>,
}

/// The dictionary `HashChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct HashChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "oldURL"))]
    pub old_url: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "newURL"))]
    pub new_url: Option<String>,
}

/// The dictionary `PageSwapEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PageSwapEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "activation"))]
    pub activation: Option<Option<NavigationActivation>>,
    #[cfg_attr(rydshift, rydshift::host(member = "viewTransition"))]
    pub view_transition: Option<Option<ViewTransition>>,
}

/// The dictionary `PageRevealEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PageRevealEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "viewTransition"))]
    pub view_transition: Option<Option<ViewTransition>>,
}

/// The dictionary `PageTransitionEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PageTransitionEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "persisted"))]
    pub persisted: Option<bool>,
}

/// The dictionary `ErrorEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ErrorEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "message"))]
    pub message: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "filename"))]
    pub filename: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "lineno"))]
    pub lineno: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "colno"))]
    pub colno: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "error"))]
    pub error: Option<JsValue>,
}

/// The dictionary `PromiseRejectionEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PromiseRejectionEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "promise"))]
    pub promise: JsValue,
    #[cfg_attr(rydshift, rydshift::host(member = "reason"))]
    pub reason: Option<JsValue>,
}

/// The enumeration `DOMParserSupportedType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DomParserSupportedType {
    #[cfg_attr(rydshift, rydshift::host(value = "text/html"))]
    TextHtml,
    #[cfg_attr(rydshift, rydshift::host(value = "text/xml"))]
    TextXml,
    #[cfg_attr(rydshift, rydshift::host(value = "application/xml"))]
    ApplicationXml,
    #[cfg_attr(rydshift, rydshift::host(value = "application/xhtml+xml"))]
    ApplicationXhtmlXml,
    #[cfg_attr(rydshift, rydshift::host(value = "image/svg+xml"))]
    ImageSvgXml,
}
