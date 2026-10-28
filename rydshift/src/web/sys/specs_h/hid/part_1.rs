// What `hid` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HidDevice {
    /// `HIDDevice.oninputreport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.inputreport_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oninputreport"))]
    pub fn oninputreport(&self) -> JsValue {
        match self.absent {}
    }

    /// `HIDDevice.oninputreport`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.inputreport_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oninputreport"))]
    pub fn set_oninputreport(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HIDDevice.opened`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.opened`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "opened"))]
    pub fn opened(&self) -> bool {
        match self.absent {}
    }

    /// `HIDDevice.vendorId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.vendorId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vendorId"))]
    pub fn vendor_id(&self) -> u16 {
        match self.absent {}
    }

    /// `HIDDevice.productId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.productId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "productId"))]
    pub fn product_id(&self) -> u16 {
        match self.absent {}
    }

    /// `HIDDevice.productName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.productName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "productName"))]
    pub fn product_name(&self) -> String {
        match self.absent {}
    }

    /// `HIDDevice.collections`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.collections`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "collections"))]
    pub fn collections(&self) -> Vec<HidCollectionInfo> {
        match self.absent {}
    }

    /// `HIDDevice.open`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.open`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
    pub fn open(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `HIDDevice.close`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws, promise))]
    pub fn close(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `HIDDevice.forget`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.forget`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forget", throws, promise))]
    pub fn forget(
        &self,
        feature: crate::web::sys::features::HidDeviceForget,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

impl HidDevice {
    /// `HIDDevice.sendReport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.sendReport`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "sendReport", throws, promise))]
    pub fn send_report(&self, report_id: u8, data: &[u8]) -> Promised<Result<(), JsError>> {
        let _ = (report_id, data);
        match self.absent {}
    }

    /// `HIDDevice.sendFeatureReport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.sendFeatureReport`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "sendFeatureReport", throws, promise)
    )]
    pub fn send_feature_report(&self, report_id: u8, data: &[u8]) -> Promised<Result<(), JsError>> {
        let _ = (report_id, data);
        match self.absent {}
    }

    /// `HIDDevice.receiveFeatureReport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDDevice.receiveFeatureReport`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "receiveFeatureReport", throws, promise)
    )]
    pub fn receive_feature_report(&self, report_id: u8) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = report_id;
        match self.absent {}
    }
}

/// `HIDConnectionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/HIDConnectionEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HIDConnectionEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HIDConnectionEvent"))]
pub struct HidConnectionEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for HidConnectionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for HidConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HidConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HidConnectionEvent {}

impl Handle for HidConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HidConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HIDConnectionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HidConnectionEvent {
    /// `new HIDConnectionEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDConnectionEvent.HIDConnectionEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "HIDConnectionEvent", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::HidConnectionEvent,
        type_: &str,
        event_init_dict: &HidConnectionEventInit,
    ) -> Result<HidConnectionEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `HIDConnectionEvent.device`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDConnectionEvent.device`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "device"))]
    pub fn device(&self) -> HidDevice {
        match self.absent {}
    }
}
