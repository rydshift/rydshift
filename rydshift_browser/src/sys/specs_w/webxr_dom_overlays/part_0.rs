// What `webxr-dom-overlays` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.domOverlayState`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.domOverlayState`).
    #[cfg_attr(rydshift, rydshift::host(getter = "domOverlayState"))]
    pub fn dom_overlay_state(
        &self,
        feature: crate::features::XrSessionDomOverlayState,
    ) -> Option<XrdomOverlayState> {
        let _ = feature;
        match self.absent {}
    }
}

impl SvgElement {
    /// `SVGElement.onbeforexrselect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforexrselect"))]
    pub fn onbeforexrselect(
        &self,
        feature: crate::features::SvgElementOnbeforexrselect,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onbeforexrselect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforexrselect"))]
    pub fn set_onbeforexrselect(
        &self,
        feature: crate::features::SvgElementOnbeforexrselect,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Document {
    /// `Document.onbeforexrselect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforexrselect"))]
    pub fn onbeforexrselect(&self, feature: crate::features::DocumentOnbeforexrselect) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onbeforexrselect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforexrselect"))]
    pub fn set_onbeforexrselect(
        &self,
        feature: crate::features::DocumentOnbeforexrselect,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl MathMlElement {
    /// `MathMLElement.onbeforexrselect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforexrselect"))]
    pub fn onbeforexrselect(
        &self,
        feature: crate::features::MathMlElementOnbeforexrselect,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.onbeforexrselect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforexrselect"))]
    pub fn set_onbeforexrselect(
        &self,
        feature: crate::features::MathMlElementOnbeforexrselect,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.onbeforexrselect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforexrselect"))]
    pub fn onbeforexrselect(
        &self,
        feature: crate::features::HtmlElementOnbeforexrselect,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onbeforexrselect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforexrselect"))]
    pub fn set_onbeforexrselect(
        &self,
        feature: crate::features::HtmlElementOnbeforexrselect,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Window {
    /// `Window.onbeforexrselect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforexrselect"))]
    pub fn onbeforexrselect(&self, feature: crate::features::WindowOnbeforexrselect) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onbeforexrselect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforexrselect"))]
    pub fn set_onbeforexrselect(
        &self,
        feature: crate::features::WindowOnbeforexrselect,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `XRDOMOverlayState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct XrdomOverlayState {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<XrdomOverlayType>,
}

/// The enumeration `XRDOMOverlayType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrdomOverlayType {
    #[cfg_attr(rydshift, rydshift::host(value = "screen"))]
    Screen,
    #[cfg_attr(rydshift, rydshift::host(value = "floating"))]
    Floating,
    #[cfg_attr(rydshift, rydshift::host(value = "head-locked"))]
    HeadLocked,
}

/// The dictionary `XRDOMOverlayInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrdomOverlayInit {
    #[cfg_attr(rydshift, rydshift::host(member = "root"))]
    pub root: Element,
}
