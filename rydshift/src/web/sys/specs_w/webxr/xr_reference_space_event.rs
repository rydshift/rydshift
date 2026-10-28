// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRReferenceSpaceEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/XRReferenceSpaceEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpaceEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRReferenceSpaceEvent"))]
pub struct XrReferenceSpaceEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for XrReferenceSpaceEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for XrReferenceSpaceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrReferenceSpaceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrReferenceSpaceEvent {}

impl Handle for XrReferenceSpaceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrReferenceSpaceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRReferenceSpaceEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrReferenceSpaceEvent {
    /// `new XRReferenceSpaceEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpaceEvent.XRReferenceSpaceEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "XRReferenceSpaceEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrReferenceSpaceEvent,
        type_: &str,
        event_init_dict: &XrReferenceSpaceEventInit,
    ) -> Result<XrReferenceSpaceEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `XRReferenceSpaceEvent.referenceSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpaceEvent.referenceSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referenceSpace"))]
    pub fn reference_space(&self) -> XrReferenceSpace {
        match self.absent {}
    }

    /// `XRReferenceSpaceEvent.transform`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpaceEvent.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(&self) -> Option<XrRigidTransform> {
        match self.absent {}
    }
}

/// `XRVisibilityMaskChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/XRVisibilityMaskChangeEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "XRVisibilityMaskChangeEvent")
)]
pub struct XrVisibilityMaskChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for XrVisibilityMaskChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for XrVisibilityMaskChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrVisibilityMaskChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrVisibilityMaskChangeEvent {}

impl Handle for XrVisibilityMaskChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrVisibilityMaskChangeEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "XRVisibilityMaskChangeEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrVisibilityMaskChangeEvent {
    /// `new XRVisibilityMaskChangeEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent.XRVisibilityMaskChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "XRVisibilityMaskChangeEvent")
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrVisibilityMaskChangeEvent,
        type_: &str,
        event_init_dict: &XrVisibilityMaskChangeEventInit,
    ) -> XrVisibilityMaskChangeEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `XRVisibilityMaskChangeEvent.session`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent.session`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "session"))]
    pub fn session(&self) -> XrSession {
        match self.absent {}
    }

    /// `XRVisibilityMaskChangeEvent.eye`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent.eye`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "eye"))]
    pub fn eye(&self) -> XrEye {
        match self.absent {}
    }

    /// `XRVisibilityMaskChangeEvent.index`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent.index`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "index"))]
    pub fn index(&self) -> u32 {
        match self.absent {}
    }

    /// `XRVisibilityMaskChangeEvent.vertices`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent.vertices`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vertices"))]
    pub fn vertices(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRVisibilityMaskChangeEvent.indices`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent.indices`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "indices"))]
    pub fn indices(&self) -> JsValue {
        match self.absent {}
    }
}
