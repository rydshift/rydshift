// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcDataChannelEvent {
    /// `new RTCDataChannelEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "RTCDataChannelEvent", throws))]
    pub fn new(
        scope: &Window,
        type_: &str,
        event_init_dict: &RtcDataChannelEventInit,
    ) -> Result<RtcDataChannelEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `RTCDataChannelEvent.channel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "channel"))]
    pub fn channel(&self) -> RtcDataChannel {
        match self.absent {}
    }
}

/// `RTCDTMFSender`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCDTMFSender).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCDTMFSender"))]
pub struct RtcdtmfSender {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for RtcdtmfSender {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RtcdtmfSender {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcdtmfSender {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcdtmfSender {}

impl Handle for RtcdtmfSender {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcdtmfSender {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCDTMFSender"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcdtmfSender {
    /// `RTCDTMFSender.insertDTMF`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "insertDTMF"))]
    pub fn insert_dtmf(&self, tones: &str) {
        let _ = tones;
        match self.absent {}
    }

    /// `RTCDTMFSender.insertDTMF`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "insertDTMF"))]
    pub fn insert_dtmf_with_duration(&self, tones: &str, duration: u32) {
        let _ = (tones, duration);
        match self.absent {}
    }

    /// `RTCDTMFSender.insertDTMF`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "insertDTMF"))]
    pub fn insert_dtmf_with_duration_and_inter_tone_gap(
        &self,
        tones: &str,
        duration: u32,
        inter_tone_gap: u32,
    ) {
        let _ = (tones, duration, inter_tone_gap);
        match self.absent {}
    }

    /// `RTCDTMFSender.ontonechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ontonechange"))]
    pub fn ontonechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCDTMFSender.ontonechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ontonechange"))]
    pub fn set_ontonechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCDTMFSender.canInsertDTMF`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDTMFSender.canInsertDTMF`).
    #[cfg_attr(rydshift, rydshift::host(getter = "canInsertDTMF"))]
    pub fn can_insert_dtmf(&self, feature: crate::features::RtcdtmfSenderCanInsertDtmf) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCDTMFSender.toneBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "toneBuffer"))]
    pub fn tone_buffer(&self) -> String {
        match self.absent {}
    }
}

/// `RTCDTMFToneChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCDTMFToneChangeEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCDTMFToneChangeEvent"))]
pub struct RtcdtmfToneChangeEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for RtcdtmfToneChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for RtcdtmfToneChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcdtmfToneChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcdtmfToneChangeEvent {}

impl Handle for RtcdtmfToneChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcdtmfToneChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCDTMFToneChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcdtmfToneChangeEvent {
    /// `new RTCDTMFToneChangeEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "RTCDTMFToneChangeEvent", throws)
    )]
    pub fn new(scope: &Window, type_: &str) -> Result<RtcdtmfToneChangeEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new RTCDTMFToneChangeEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "RTCDTMFToneChangeEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &RtcdtmfToneChangeEventInit,
    ) -> Result<RtcdtmfToneChangeEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `RTCDTMFToneChangeEvent.tone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "tone"))]
    pub fn tone(&self) -> String {
        match self.absent {}
    }
}
