// What `keyboard-map` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Keyboard {
    /// `Keyboard.getLayoutMap`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard.getLayoutMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getLayoutMap", throws, promise))]
    pub fn get_layout_map(
        &self,
        feature: crate::web::sys::features::KeyboardGetLayoutMap,
    ) -> Promised<Result<KeyboardLayoutMap, JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// `KeyboardLayoutMap`: [MDN](https://developer.mozilla.org/docs/Web/API/KeyboardLayoutMap).
/// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "KeyboardLayoutMap"))]
pub struct KeyboardLayoutMap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for KeyboardLayoutMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for KeyboardLayoutMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for KeyboardLayoutMap {}

impl Handle for KeyboardLayoutMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for KeyboardLayoutMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "KeyboardLayoutMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl KeyboardLayoutMap {
    /// `KeyboardLayoutMap.size`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `KeyboardLayoutMap.get`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self, key: &str) -> Option<String> {
        let _ = key;
        match self.absent {}
    }

    /// `KeyboardLayoutMap.has`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `KeyboardLayoutMap.entries`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap.entries`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, String)> {
        match self.absent {}
    }

    /// `KeyboardLayoutMap.keys`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap.keys`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `KeyboardLayoutMap.values`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }
}
