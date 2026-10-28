// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Plugin`: [MDN](https://developer.mozilla.org/docs/Web/API/Plugin).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Plugin"))]
pub struct Plugin {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Plugin {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Plugin {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Plugin {}

impl Handle for Plugin {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Plugin {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Plugin"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Plugin {
    /// `Plugin.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `Plugin.description`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.description`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Plugin.filename`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.filename`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "filename"))]
    pub fn filename(&self) -> String {
        match self.absent {}
    }

    /// `Plugin.length`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `Plugin.item`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, feature: crate::web::sys::features::PluginItem, index: u32) -> JsValue {
        let _ = (feature, index);
        match self.absent {}
    }

    /// `Plugin.namedItem`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Plugin.namedItem`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "namedItem"))]
    pub fn named_item(
        &self,
        feature: crate::web::sys::features::PluginNamedItem,
        name: &str,
    ) -> JsValue {
        let _ = (feature, name);
        match self.absent {}
    }
}

/// `MimeType`: [MDN](https://developer.mozilla.org/docs/Web/API/MimeType).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeType`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MimeType"))]
pub struct MimeType {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MimeType {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MimeType {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MimeType {}

impl Handle for MimeType {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MimeType {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MimeType"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MimeType {
    /// `MimeType.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeType.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `MimeType.description`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeType.description`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `MimeType.suffixes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeType.suffixes`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "suffixes"))]
    pub fn suffixes(&self) -> String {
        match self.absent {}
    }

    /// `MimeType.enabledPlugin`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MimeType.enabledPlugin`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "enabledPlugin"))]
    pub fn enabled_plugin(&self) -> Plugin {
        match self.absent {}
    }
}
