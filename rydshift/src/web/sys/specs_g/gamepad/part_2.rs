// What `gamepad` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlBodyElement {
    /// `HTMLBodyElement.ongamepadconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongamepadconnected"))]
    pub fn ongamepadconnected(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOngamepadconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLBodyElement.ongamepadconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongamepadconnected"))]
    pub fn set_ongamepadconnected(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOngamepadconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLBodyElement.ongamepaddisconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongamepaddisconnected"))]
    pub fn ongamepaddisconnected(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOngamepaddisconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLBodyElement.ongamepaddisconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongamepaddisconnected"))]
    pub fn set_ongamepaddisconnected(
        &self,
        feature: crate::web::sys::features::HtmlBodyElementOngamepaddisconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Window {
    /// `Window.ongamepadconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongamepadconnected"))]
    pub fn ongamepadconnected(
        &self,
        feature: crate::web::sys::features::WindowOngamepadconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.ongamepadconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongamepadconnected"))]
    pub fn set_ongamepadconnected(
        &self,
        feature: crate::web::sys::features::WindowOngamepadconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.ongamepaddisconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongamepaddisconnected"))]
    pub fn ongamepaddisconnected(
        &self,
        feature: crate::web::sys::features::WindowOngamepaddisconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.ongamepaddisconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongamepaddisconnected"))]
    pub fn set_ongamepaddisconnected(
        &self,
        feature: crate::web::sys::features::WindowOngamepaddisconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.getGamepads`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getGamepads", throws))]
    pub fn get_gamepads(&self) -> Result<Vec<Option<Gamepad>>, SecurityError> {
        match self.absent {}
    }
}

impl HtmlFrameSetElement {
    /// `HTMLFrameSetElement.ongamepadconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongamepadconnected"))]
    pub fn ongamepadconnected(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOngamepadconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.ongamepadconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongamepadconnected"))]
    pub fn set_ongamepadconnected(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOngamepadconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLFrameSetElement.ongamepaddisconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongamepaddisconnected"))]
    pub fn ongamepaddisconnected(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOngamepaddisconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.ongamepaddisconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongamepaddisconnected"))]
    pub fn set_ongamepaddisconnected(
        &self,
        feature: crate::web::sys::features::HtmlFrameSetElementOngamepaddisconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The enumeration `GamepadMappingType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GamepadMappingType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "xr-standard"))]
    XrStandard,
}

/// The enumeration `GamepadHapticEffectType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GamepadHapticEffectType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "dual-rumble"))]
    DualRumble,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "trigger-rumble"))]
    TriggerRumble,
}
