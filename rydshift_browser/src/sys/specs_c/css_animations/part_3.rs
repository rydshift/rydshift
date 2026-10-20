// What `css-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.onanimationstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onanimationstart"))]
    pub fn onanimationstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onanimationstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onanimationstart"))]
    pub fn set_onanimationstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onanimationiteration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onanimationiteration"))]
    pub fn onanimationiteration(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onanimationiteration`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onanimationiteration"))]
    pub fn set_onanimationiteration(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onanimationend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onanimationend"))]
    pub fn onanimationend(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onanimationend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onanimationend"))]
    pub fn set_onanimationend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onanimationcancel`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onanimationcancel"))]
    pub fn onanimationcancel(&self, feature: crate::features::WindowOnanimationcancel) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onanimationcancel`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onanimationcancel"))]
    pub fn set_onanimationcancel(
        &self,
        feature: crate::features::WindowOnanimationcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `AnimationEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AnimationEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "animationName"))]
    pub animation_name: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "elapsedTime"))]
    pub elapsed_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "pseudoElement"))]
    pub pseudo_element: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "animation"))]
    pub animation: Option<Option<CssAnimation>>,
}
