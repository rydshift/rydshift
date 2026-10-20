// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XsltProcessor {
    /// `new XSLTProcessor(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.XSLTProcessor`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "XSLTProcessor", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::XsltProcessor,
    ) -> Result<XsltProcessor, JsError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `XSLTProcessor.importStylesheet`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.importStylesheet`).
    #[cfg_attr(rydshift, rydshift::host(method = "importStylesheet", throws))]
    pub fn import_stylesheet(&self, style: &Node) -> Result<(), JsError> {
        let _ = style;
        match self.absent {}
    }

    /// `XSLTProcessor.transformToFragment`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.transformToFragment`).
    #[cfg_attr(rydshift, rydshift::host(method = "transformToFragment", throws))]
    pub fn transform_to_fragment(
        &self,
        source: &Node,
        output: &Document,
    ) -> Result<DocumentFragment, JsError> {
        let _ = (source, output);
        match self.absent {}
    }

    /// `XSLTProcessor.transformToDocument`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.transformToDocument`).
    #[cfg_attr(rydshift, rydshift::host(method = "transformToDocument", throws))]
    pub fn transform_to_document(&self, source: &Node) -> Result<Document, JsError> {
        let _ = source;
        match self.absent {}
    }

    /// `XSLTProcessor.setParameter`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.setParameter`).
    #[cfg_attr(rydshift, rydshift::host(method = "setParameter", throws))]
    pub fn set_parameter(
        &self,
        namespace_uri: &str,
        local_name: &str,
        value: &JsValue,
    ) -> Result<(), JsError> {
        let _ = (namespace_uri, local_name, value);
        match self.absent {}
    }

    /// `XSLTProcessor.getParameter`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.getParameter`).
    #[cfg_attr(rydshift, rydshift::host(method = "getParameter"))]
    pub fn get_parameter(&self, namespace_uri: &str, local_name: &str) -> JsValue {
        let _ = (namespace_uri, local_name);
        match self.absent {}
    }

    /// `XSLTProcessor.removeParameter`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.removeParameter`).
    #[cfg_attr(rydshift, rydshift::host(method = "removeParameter", throws))]
    pub fn remove_parameter(&self, namespace_uri: &str, local_name: &str) -> Result<(), JsError> {
        let _ = (namespace_uri, local_name);
        match self.absent {}
    }

    /// `XSLTProcessor.clearParameters`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.clearParameters`).
    #[cfg_attr(rydshift, rydshift::host(method = "clearParameters"))]
    pub fn clear_parameters(&self) {
        match self.absent {}
    }

    /// `XSLTProcessor.reset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor.reset`).
    #[cfg_attr(rydshift, rydshift::host(method = "reset"))]
    pub fn reset(&self) {
        match self.absent {}
    }
}

impl Window {
    /// `Window.event`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "event"))]
    pub fn event(&self, feature: crate::features::WindowEvent) -> Option<Event> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `EventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct EventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
}

/// The dictionary `CustomEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CustomEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "detail"))]
    pub detail: Option<JsValue>,
}

/// The dictionary `AddEventListenerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AddEventListenerOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "capture"))]
    pub capture: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "passive"))]
    pub passive: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "once"))]
    pub once: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `EventListenerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct EventListenerOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "capture"))]
    pub capture: Option<bool>,
}

/// The dictionary `MutationObserverInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MutationObserverInit {
    #[cfg_attr(rydshift, rydshift::host(member = "childList"))]
    pub child_list: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "attributes"))]
    pub attributes: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "characterData"))]
    pub character_data: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "subtree"))]
    pub subtree: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "attributeOldValue"))]
    pub attribute_old_value: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "characterDataOldValue"))]
    pub character_data_old_value: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "attributeFilter"))]
    pub attribute_filter: Option<Vec<String>>,
}
