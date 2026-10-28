// What `presentation-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.presentation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.presentation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentation", throws))]
    pub fn presentation(
        &self,
        feature: crate::web::sys::features::NavigatorPresentation,
    ) -> Result<Presentation, JsError> {
        let _ = feature;
        match self.absent {}
    }
}

/// `Presentation`: [MDN](https://developer.mozilla.org/docs/Web/API/Presentation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Presentation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Presentation"))]
pub struct Presentation {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Presentation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Presentation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Presentation {}

impl Handle for Presentation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Presentation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Presentation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Presentation {
    /// `Presentation.defaultRequest`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Presentation.defaultRequest`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "defaultRequest"))]
    pub fn default_request(&self) -> Option<PresentationRequest> {
        match self.absent {}
    }

    /// `Presentation.defaultRequest`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Presentation.defaultRequest`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "defaultRequest"))]
    pub fn set_default_request(&self, value: Option<&PresentationRequest>) {
        let _ = value;
        match self.absent {}
    }

    /// `Presentation.receiver`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Presentation.receiver`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "receiver"))]
    pub fn receiver(
        &self,
        feature: crate::web::sys::features::PresentationReceiver,
    ) -> Option<PresentationReceiver> {
        let _ = feature;
        match self.absent {}
    }
}

/// `PresentationRequest`: [MDN](https://developer.mozilla.org/docs/Web/API/PresentationRequest).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PresentationRequest"))]
pub struct PresentationRequest {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for PresentationRequest {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PresentationRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PresentationRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PresentationRequest {}

impl Handle for PresentationRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PresentationRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PresentationRequest"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PresentationRequest {
    /// `new PresentationRequest(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest.PresentationRequest`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PresentationRequest", throws)
    )]
    pub fn new_with_str(
        scope: &Window,
        feature: crate::web::sys::features::PresentationRequest,
        url: &str,
    ) -> Result<PresentationRequest, JsError> {
        let _ = (feature, url);
        match scope.absent {}
    }

    /// `new PresentationRequest(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest.PresentationRequest`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PresentationRequest", throws)
    )]
    pub fn new_with_str_sequence(
        scope: &Window,
        feature: crate::web::sys::features::PresentationRequest,
        urls: &[&str],
    ) -> Result<PresentationRequest, JsError> {
        let _ = (feature, urls);
        match scope.absent {}
    }

    /// `PresentationRequest.start`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest.start`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws, promise))]
    pub fn start(&self) -> Promised<Result<PresentationConnection, JsError>> {
        match self.absent {}
    }

    /// `PresentationRequest.reconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest.reconnect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reconnect", throws, promise))]
    pub fn reconnect(
        &self,
        presentation_id: &str,
    ) -> Promised<Result<PresentationConnection, NotFoundError>> {
        let _ = presentation_id;
        match self.absent {}
    }

    /// `PresentationRequest.getAvailability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest.getAvailability`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getAvailability", throws, promise)
    )]
    pub fn get_availability(
        &self,
    ) -> Promised<Result<PresentationAvailability, NotSupportedError>> {
        match self.absent {}
    }

    /// `PresentationRequest.onconnectionavailable`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest.connectionavailable_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnectionavailable"))]
    pub fn onconnectionavailable(&self) -> JsValue {
        match self.absent {}
    }

    /// `PresentationRequest.onconnectionavailable`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest.connectionavailable_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnectionavailable"))]
    pub fn set_onconnectionavailable(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
