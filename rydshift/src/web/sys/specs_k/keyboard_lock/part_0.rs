// What `keyboard-lock` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.keyboard`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.keyboard`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "keyboard"))]
    pub fn keyboard(&self, feature: crate::web::sys::features::NavigatorKeyboard) -> Keyboard {
        let _ = feature;
        match self.absent {}
    }
}

/// `Keyboard`: [MDN](https://developer.mozilla.org/docs/Web/API/Keyboard).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Keyboard"))]
pub struct Keyboard {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Keyboard {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Keyboard {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Keyboard {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Keyboard {}

impl Handle for Keyboard {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Keyboard {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Keyboard"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Keyboard {
    /// `Keyboard.lock`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard.lock`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "lock", throws, promise))]
    pub fn lock(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `Keyboard.lock`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard.lock`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "lock", throws, promise))]
    pub fn lock_with_key_codes(&self, key_codes: &[&str]) -> Promised<Result<(), JsError>> {
        let _ = key_codes;
        match self.absent {}
    }

    /// `Keyboard.unlock`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard.unlock`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unlock"))]
    pub fn unlock(&self) {
        match self.absent {}
    }
}
