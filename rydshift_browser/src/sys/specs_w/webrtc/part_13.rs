// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcDataChannel {
    /// `RTCDataChannel.bufferedAmountLowThreshold`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "bufferedAmountLowThreshold"))]
    pub fn set_buffered_amount_low_threshold(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDataChannel.onopen`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onopen"))]
    pub fn onopen(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCDataChannel.onopen`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onopen"))]
    pub fn set_onopen(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDataChannel.onbufferedamountlow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onbufferedamountlow"))]
    pub fn onbufferedamountlow(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCDataChannel.onbufferedamountlow`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onbufferedamountlow"))]
    pub fn set_onbufferedamountlow(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDataChannel.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCDataChannel.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDataChannel.onclosing`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDataChannel.closing_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onclosing"))]
    pub fn onclosing(&self, feature: crate::features::RtcDataChannelOnclosing) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCDataChannel.onclosing`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDataChannel.closing_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onclosing"))]
    pub fn set_onclosing(
        &self,
        feature: crate::features::RtcDataChannelOnclosing,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `RTCDataChannel.onclose`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onclose"))]
    pub fn onclose(&self) -> JsValue {
        match self.absent {}
    }
}

impl RtcDataChannel {
    /// `RTCDataChannel.onclose`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onclose"))]
    pub fn set_onclose(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDataChannel.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `RTCDataChannel.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCDataChannel.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDataChannel.binaryType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "binaryType"))]
    pub fn binary_type(&self) -> BinaryType {
        match self.absent {}
    }

    /// `RTCDataChannel.binaryType`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "binaryType"))]
    pub fn set_binary_type(&self, value: BinaryType) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDataChannel.send`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "send", throws))]
    pub fn send_with_str(&self, data: &str) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `RTCDataChannel.send`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "send", throws))]
    pub fn send_with_blob(&self, data: &Blob) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `RTCDataChannel.send`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "send", throws))]
    pub fn send_with_array_buffer(&self, data: &JsValue) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `RTCDataChannel.send`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "send", throws))]
    pub fn send_with_array_buffer_view(&self, data: &[u8]) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }
}

/// `RTCDataChannelEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCDataChannelEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCDataChannelEvent"))]
pub struct RtcDataChannelEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for RtcDataChannelEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for RtcDataChannelEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcDataChannelEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcDataChannelEvent {}

impl Handle for RtcDataChannelEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcDataChannelEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCDataChannelEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
