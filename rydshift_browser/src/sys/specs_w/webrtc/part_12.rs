// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcSctpTransport {
    /// `RTCSctpTransport.transport`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "transport"))]
    pub fn transport(&self) -> RtcDtlsTransport {
        match self.absent {}
    }

    /// `RTCSctpTransport.state`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "state"))]
    pub fn state(&self) -> RtcSctpTransportState {
        match self.absent {}
    }

    /// `RTCSctpTransport.maxMessageSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "maxMessageSize"))]
    pub fn max_message_size(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `RTCSctpTransport.maxChannels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "maxChannels"))]
    pub fn max_channels(&self) -> Option<u16> {
        match self.absent {}
    }

    /// `RTCSctpTransport.onstatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onstatechange"))]
    pub fn onstatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCSctpTransport.onstatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onstatechange"))]
    pub fn set_onstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `RTCDataChannel`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCDataChannel).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCDataChannel"))]
pub struct RtcDataChannel {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for RtcDataChannel {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RtcDataChannel {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcDataChannel {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcDataChannel {}

impl Handle for RtcDataChannel {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcDataChannel {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCDataChannel"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcDataChannel {
    /// `RTCDataChannel.label`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `RTCDataChannel.ordered`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ordered"))]
    pub fn ordered(&self) -> bool {
        match self.absent {}
    }

    /// `RTCDataChannel.maxPacketLifeTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "maxPacketLifeTime"))]
    pub fn max_packet_life_time(&self) -> Option<u16> {
        match self.absent {}
    }

    /// `RTCDataChannel.maxRetransmits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "maxRetransmits"))]
    pub fn max_retransmits(&self) -> Option<u16> {
        match self.absent {}
    }

    /// `RTCDataChannel.protocol`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "protocol"))]
    pub fn protocol(&self) -> String {
        match self.absent {}
    }

    /// `RTCDataChannel.negotiated`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "negotiated"))]
    pub fn negotiated(&self) -> bool {
        match self.absent {}
    }

    /// `RTCDataChannel.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "id"))]
    pub fn id(&self) -> Option<u16> {
        match self.absent {}
    }

    /// `RTCDataChannel.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "readyState"))]
    pub fn ready_state(&self) -> RtcDataChannelState {
        match self.absent {}
    }

    /// `RTCDataChannel.bufferedAmount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "bufferedAmount"))]
    pub fn buffered_amount(&self) -> u32 {
        match self.absent {}
    }

    /// `RTCDataChannel.bufferedAmountLowThreshold`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "bufferedAmountLowThreshold"))]
    pub fn buffered_amount_low_threshold(&self) -> u32 {
        match self.absent {}
    }
}
