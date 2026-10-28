// What `element-capture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RestrictionTarget`: [MDN](https://developer.mozilla.org/docs/Web/API/RestrictionTarget).
/// Shipped by Blink, not by every engine (browser-compat-data `api.RestrictionTarget`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RestrictionTarget"))]
pub struct RestrictionTarget {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RestrictionTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RestrictionTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RestrictionTarget {}

impl Handle for RestrictionTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RestrictionTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RestrictionTarget"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RestrictionTarget {
    /// `RestrictionTarget.fromElement`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RestrictionTarget.fromElement_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "RestrictionTarget.fromElement", throws, promise)
    )]
    pub fn from_element(
        scope: &Global,
        feature: crate::web::sys::features::RestrictionTarget,
        element: &Element,
    ) -> Promised<Result<RestrictionTarget, JsError>> {
        let _ = (feature, element);
        match scope.absent {}
    }
}

impl BrowserCaptureMediaStreamTrack {
    /// `BrowserCaptureMediaStreamTrack.restrictTo`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack.restrictTo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "restrictTo", throws, promise))]
    pub fn restrict_to(
        &self,
        feature: crate::web::sys::features::BrowserCaptureMediaStreamTrackRestrictTo,
        restriction_target: Option<&RestrictionTarget>,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, restriction_target);
        match self.absent {}
    }
}
