// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcDtlsTransport {
    /// `RTCDtlsTransport.iceTransport`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.iceTransport`).
    #[cfg_attr(rydshift, rydshift::host(getter = "iceTransport"))]
    pub fn ice_transport(
        &self,
        feature: crate::features::RtcDtlsTransportIceTransport,
    ) -> EventTarget {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCDtlsTransport.state`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "state"))]
    pub fn state(&self) -> RtcDtlsTransportState {
        match self.absent {}
    }

    /// `RTCDtlsTransport.getRemoteCertificates`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.getRemoteCertificates`).
    #[cfg_attr(rydshift, rydshift::host(method = "getRemoteCertificates"))]
    pub fn get_remote_certificates(
        &self,
        feature: crate::features::RtcDtlsTransportGetRemoteCertificates,
    ) -> Vec<Vec<u8>> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCDtlsTransport.onstatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onstatechange"))]
    pub fn onstatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCDtlsTransport.onstatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onstatechange"))]
    pub fn set_onstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDtlsTransport.onerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.error_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onerror"))]
    pub fn onerror(&self, feature: crate::features::RtcDtlsTransportOnerror) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCDtlsTransport.onerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.error_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onerror"))]
    pub fn set_onerror(
        &self,
        feature: crate::features::RtcDtlsTransportOnerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `RTCIceTransport`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCIceTransport).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport`).
#[cfg_attr(rydshift, rydshift::host(interface = "RTCIceTransport"))]
pub struct RtcIceTransport {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for RtcIceTransport {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RtcIceTransport {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcIceTransport {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcIceTransport {}

impl Handle for RtcIceTransport {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcIceTransport {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCIceTransport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
