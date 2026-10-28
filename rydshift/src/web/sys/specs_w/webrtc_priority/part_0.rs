// What `webrtc-priority` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcDataChannel {
    /// `RTCDataChannel.priority`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.RTCDataChannel.priority`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "priority"))]
    pub fn priority(
        &self,
        feature: crate::web::sys::features::RtcDataChannelPriority,
    ) -> RtcPriorityType {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `RTCPriorityType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcPriorityType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "very-low"))]
    VeryLow,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "high"))]
    High,
}
