// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PluginArray`: [MDN](https://developer.mozilla.org/docs/Web/API/PluginArray).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PluginArray"))]
pub struct PluginArray {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PluginArray {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PluginArray {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PluginArray {}

impl Handle for PluginArray {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PluginArray {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PluginArray"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PluginArray {
    /// `PluginArray.refresh`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray.refresh`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "refresh"))]
    pub fn refresh(&self) {
        match self.absent {}
    }

    /// `PluginArray.length`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `PluginArray.item`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(
        &self,
        feature: crate::web::sys::features::PluginArrayItem,
        index: u32,
    ) -> Option<Plugin> {
        let _ = (feature, index);
        match self.absent {}
    }

    /// `PluginArray.namedItem`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PluginArray.namedItem`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "namedItem"))]
    pub fn named_item(
        &self,
        feature: crate::web::sys::features::PluginArrayNamedItem,
        name: &str,
    ) -> Option<Plugin> {
        let _ = (feature, name);
        match self.absent {}
    }
}

/// `MimeTypeArray`: [MDN](https://developer.mozilla.org/docs/Web/API/MimeTypeArray).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MimeTypeArray"))]
pub struct MimeTypeArray {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MimeTypeArray {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MimeTypeArray {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MimeTypeArray {}

impl Handle for MimeTypeArray {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MimeTypeArray {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MimeTypeArray"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MimeTypeArray {
    /// `MimeTypeArray.length`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `MimeTypeArray.item`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(
        &self,
        feature: crate::web::sys::features::MimeTypeArrayItem,
        index: u32,
    ) -> JsValue {
        let _ = (feature, index);
        match self.absent {}
    }

    /// `MimeTypeArray.namedItem`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeTypeArray.namedItem`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "namedItem"))]
    pub fn named_item(
        &self,
        feature: crate::web::sys::features::MimeTypeArrayNamedItem,
        name: &str,
    ) -> JsValue {
        let _ = (feature, name);
        match self.absent {}
    }
}
