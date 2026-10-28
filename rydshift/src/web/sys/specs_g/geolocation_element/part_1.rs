// What `geolocation-element` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlGeolocationElement {
    /// `HTMLGeolocationElement.onvalidationstatuschange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.validationstatuschange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onvalidationstatuschange"))]
    pub fn onvalidationstatuschange(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.onvalidationstatuschange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.validationstatuschange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onvalidationstatuschange"))]
    pub fn set_onvalidationstatuschange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLGeolocationElement.initialPermissionStatus`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.initialPermissionStatus`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "initialPermissionStatus"))]
    pub fn initial_permission_status(&self) -> PermissionState {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.permissionStatus`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.permissionStatus`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "permissionStatus"))]
    pub fn permission_status(&self) -> PermissionState {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.onpromptaction`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.promptaction_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpromptaction"))]
    pub fn onpromptaction(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.onpromptaction`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.promptaction_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpromptaction"))]
    pub fn set_onpromptaction(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLGeolocationElement.onpromptdismiss`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.promptdismiss_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpromptdismiss"))]
    pub fn onpromptdismiss(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLGeolocationElement.onpromptdismiss`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement.promptdismiss_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpromptdismiss"))]
    pub fn set_onpromptdismiss(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// The enumeration `ActivationBlockersMixinBlockerReason`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ActivationBlockersMixinBlockerReason {
    #[cfg_attr(rydshift, rydshift_tool::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "illegal_subframe"))]
    IllegalSubframe,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unsuccessful_registration"))]
    UnsuccessfulRegistration,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "recently_attached"))]
    RecentlyAttached,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "intersection_changed"))]
    IntersectionChanged,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "intersection_out_of_viewport_or_clipped")
    )]
    IntersectionOutOfViewportOrClipped,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "intersection_occluded_or_distorted")
    )]
    IntersectionOccludedOrDistorted,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "style_invalid"))]
    StyleInvalid,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "type_invalid"))]
    TypeInvalid,
}
