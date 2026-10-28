// What `virtual-keyboard` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlElement {
    /// `HTMLElement.virtualKeyboardPolicy`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLElement.virtualKeyboardPolicy`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "virtualKeyboardPolicy"))]
    pub fn virtual_keyboard_policy(
        &self,
        feature: crate::web::sys::features::HtmlElementVirtualKeyboardPolicy,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.virtualKeyboardPolicy`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLElement.virtualKeyboardPolicy`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "virtualKeyboardPolicy"))]
    pub fn set_virtual_keyboard_policy(
        &self,
        feature: crate::web::sys::features::HtmlElementVirtualKeyboardPolicy,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.virtualKeyboard`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.virtualKeyboard`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "virtualKeyboard"))]
    pub fn virtual_keyboard(
        &self,
        feature: crate::web::sys::features::NavigatorVirtualKeyboard,
    ) -> VirtualKeyboard {
        let _ = feature;
        match self.absent {}
    }
}

/// `VirtualKeyboard`: [MDN](https://developer.mozilla.org/docs/Web/API/VirtualKeyboard).
/// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VirtualKeyboard"))]
pub struct VirtualKeyboard {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for VirtualKeyboard {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for VirtualKeyboard {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VirtualKeyboard {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VirtualKeyboard {}

impl Handle for VirtualKeyboard {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VirtualKeyboard {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VirtualKeyboard"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VirtualKeyboard {
    /// `VirtualKeyboard.show`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard.show`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "show"))]
    pub fn show(&self) {
        match self.absent {}
    }

    /// `VirtualKeyboard.hide`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard.hide`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hide"))]
    pub fn hide(&self) {
        match self.absent {}
    }

    /// `VirtualKeyboard.boundingRect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard.boundingRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "boundingRect"))]
    pub fn bounding_rect(&self) -> DomRect {
        match self.absent {}
    }

    /// `VirtualKeyboard.overlaysContent`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard.overlaysContent`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "overlaysContent"))]
    pub fn overlays_content(&self) -> bool {
        match self.absent {}
    }

    /// `VirtualKeyboard.overlaysContent`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard.overlaysContent`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "overlaysContent"))]
    pub fn set_overlays_content(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `VirtualKeyboard.ongeometrychange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard.geometrychange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongeometrychange"))]
    pub fn ongeometrychange(&self) -> JsValue {
        match self.absent {}
    }

    /// `VirtualKeyboard.ongeometrychange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard.geometrychange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongeometrychange"))]
    pub fn set_ongeometrychange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
