// What `ink-enhancement` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.ink`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.ink`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ink"))]
    pub fn ink(&self, feature: crate::web::sys::features::NavigatorInk) -> Ink {
        let _ = feature;
        match self.absent {}
    }
}

/// `Ink`: [MDN](https://developer.mozilla.org/docs/Web/API/Ink).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Ink`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Ink"))]
pub struct Ink {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Ink {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Ink {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Ink {}

impl Handle for Ink {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Ink {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Ink"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Ink {
    /// `Ink.requestPresenter`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Ink.requestPresenter`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestPresenter", throws, promise)
    )]
    pub fn request_presenter(&self) -> Promised<Result<DelegatedInkTrailPresenter, JsError>> {
        match self.absent {}
    }

    /// `Ink.requestPresenter`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Ink.requestPresenter`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestPresenter", throws, promise)
    )]
    pub fn request_presenter_with_param(
        &self,
        param: &InkPresenterParam,
    ) -> Promised<Result<DelegatedInkTrailPresenter, JsError>> {
        let _ = param;
        match self.absent {}
    }
}

/// `DelegatedInkTrailPresenter`: [MDN](https://developer.mozilla.org/docs/Web/API/DelegatedInkTrailPresenter).
/// Shipped by Blink, not by every engine (browser-compat-data `api.DelegatedInkTrailPresenter`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DelegatedInkTrailPresenter"))]
pub struct DelegatedInkTrailPresenter {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DelegatedInkTrailPresenter {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DelegatedInkTrailPresenter {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DelegatedInkTrailPresenter {}

impl Handle for DelegatedInkTrailPresenter {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DelegatedInkTrailPresenter {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "DelegatedInkTrailPresenter")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DelegatedInkTrailPresenter {
    /// `DelegatedInkTrailPresenter.presentationArea`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.DelegatedInkTrailPresenter.presentationArea`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentationArea"))]
    pub fn presentation_area(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `DelegatedInkTrailPresenter.updateInkTrailStartPoint`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.DelegatedInkTrailPresenter.updateInkTrailStartPoint`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateInkTrailStartPoint"))]
    pub fn update_ink_trail_start_point(&self, event: &PointerEvent, style: &InkTrailStyle) {
        let _ = (event, style);
        match self.absent {}
    }
}

/// The dictionary `InkPresenterParam`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct InkPresenterParam {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "presentationArea"))]
    pub presentation_area: Option<Option<Element>>,
}

/// The dictionary `InkTrailStyle`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct InkTrailStyle {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "color"))]
    pub color: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "diameter"))]
    pub diameter: f64,
}
