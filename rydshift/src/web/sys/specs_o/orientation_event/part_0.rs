// What `orientation-event` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.ondeviceorientation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondeviceorientation"))]
    pub fn ondeviceorientation(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.ondeviceorientation`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondeviceorientation"))]
    pub fn set_ondeviceorientation(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.ondeviceorientationabsolute`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.deviceorientationabsolute_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondeviceorientationabsolute"))]
    pub fn ondeviceorientationabsolute(
        &self,
        feature: crate::web::sys::features::WindowOndeviceorientationabsolute,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.ondeviceorientationabsolute`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.deviceorientationabsolute_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondeviceorientationabsolute"))]
    pub fn set_ondeviceorientationabsolute(
        &self,
        feature: crate::web::sys::features::WindowOndeviceorientationabsolute,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.ondevicemotion`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondevicemotion"))]
    pub fn ondevicemotion(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.ondevicemotion`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondevicemotion"))]
    pub fn set_ondevicemotion(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `DeviceOrientationEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/DeviceOrientationEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DeviceOrientationEvent"))]
pub struct DeviceOrientationEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for DeviceOrientationEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for DeviceOrientationEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DeviceOrientationEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DeviceOrientationEvent {}

impl Handle for DeviceOrientationEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DeviceOrientationEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DeviceOrientationEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DeviceOrientationEvent {
    /// `new DeviceOrientationEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DeviceOrientationEvent.DeviceOrientationEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "DeviceOrientationEvent", throws)
    )]
    pub fn new(scope: &Window, type_: &str) -> Result<DeviceOrientationEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new DeviceOrientationEvent(..)`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DeviceOrientationEvent.DeviceOrientationEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "DeviceOrientationEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &DeviceOrientationEventInit,
    ) -> Result<DeviceOrientationEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `DeviceOrientationEvent.alpha`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "alpha"))]
    pub fn alpha(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `DeviceOrientationEvent.beta`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "beta"))]
    pub fn beta(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `DeviceOrientationEvent.gamma`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gamma"))]
    pub fn gamma(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `DeviceOrientationEvent.absolute`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.absolute`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "absolute"))]
    pub fn absolute(
        &self,
        feature: crate::web::sys::features::DeviceOrientationEventAbsolute,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `DeviceOrientationEvent.requestPermission`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.requestPermission_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "DeviceOrientationEvent.requestPermission",
            throws,
            promise
        )
    )]
    pub fn request_permission(
        scope: &Window,
        feature: crate::web::sys::features::DeviceOrientationEventRequestPermission,
    ) -> Promised<Result<PermissionState, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `DeviceOrientationEvent.requestPermission`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.requestPermission_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "DeviceOrientationEvent.requestPermission",
            throws,
            promise
        )
    )]
    pub fn request_permission_with_absolute(
        scope: &Window,
        feature: crate::web::sys::features::DeviceOrientationEventRequestPermission,
        absolute: bool,
    ) -> Promised<Result<PermissionState, JsError>> {
        let _ = (feature, absolute);
        match scope.absent {}
    }
}
