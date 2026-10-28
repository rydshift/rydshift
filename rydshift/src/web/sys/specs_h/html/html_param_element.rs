// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLParamElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLParamElement).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLParamElement"))]
pub struct HtmlParamElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlParamElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlParamElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlParamElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlParamElement {}

impl Handle for HtmlParamElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlParamElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLParamElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlParamElement {
    /// `HTMLParamElement.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLParamElement.name`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLParamElement.value`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLParamElement.value`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLParamElement.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLParamElement.type`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLParamElement.valueType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement.valueType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "valueType"))]
    pub fn value_type(&self) -> String {
        match self.absent {}
    }

    /// `HTMLParamElement.valueType`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement.valueType`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "valueType"))]
    pub fn set_value_type(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `External`: [MDN](https://developer.mozilla.org/docs/Web/API/External).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.External`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "External"))]
pub struct External {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for External {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for External {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for External {}

impl Handle for External {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for External {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "External"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl External {
    /// `External.AddSearchProvider`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.External.AddSearchProvider`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "AddSearchProvider"))]
    pub fn add_search_provider(&self) {
        match self.absent {}
    }

    /// `External.IsSearchProviderInstalled`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.External.IsSearchProviderInstalled`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "IsSearchProviderInstalled"))]
    pub fn is_search_provider_installed(
        &self,
        feature: crate::web::sys::features::ExternalIsSearchProviderInstalled,
    ) {
        let _ = feature;
        match self.absent {}
    }
}
