// What `hid` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HID`: [MDN](https://developer.mozilla.org/docs/Web/API/HID).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HID`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HID"))]
pub struct Hid {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Hid {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Hid {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Hid {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Hid {}

impl Handle for Hid {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Hid {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HID"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Hid {
    /// `HID.onconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HID.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnect"))]
    pub fn onconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `HID.onconnect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HID.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnect"))]
    pub fn set_onconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HID.ondisconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HID.disconnect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondisconnect"))]
    pub fn ondisconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `HID.ondisconnect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HID.disconnect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondisconnect"))]
    pub fn set_ondisconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HID.getDevices`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HID.getDevices`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDevices", throws, promise))]
    pub fn get_devices(&self) -> Promised<Result<Vec<HidDevice>, JsError>> {
        match self.absent {}
    }

    /// `HID.requestDevice`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HID.requestDevice`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestDevice", throws, promise)
    )]
    pub fn request_device(
        &self,
        options: &HidDeviceRequestOptions,
    ) -> Promised<Result<Vec<HidDevice>, JsError>> {
        let _ = options;
        match self.absent {}
    }
}

/// `HIDDevice`: [MDN](https://developer.mozilla.org/docs/Web/API/HIDDevice).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HIDDevice"))]
pub struct HidDevice {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for HidDevice {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for HidDevice {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HidDevice {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HidDevice {}

impl Handle for HidDevice {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HidDevice {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HIDDevice"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
