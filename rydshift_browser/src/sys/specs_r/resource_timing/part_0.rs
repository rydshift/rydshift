// What `resource-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Performance {
    /// `Performance.clearResourceTimings`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clearResourceTimings"))]
    pub fn clear_resource_timings(&self) {
        match self.absent {}
    }

    /// `Performance.setResourceTimingBufferSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setResourceTimingBufferSize"))]
    pub fn set_resource_timing_buffer_size(&self, max_size: u32) {
        let _ = max_size;
        match self.absent {}
    }

    /// `Performance.onresourcetimingbufferfull`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onresourcetimingbufferfull"))]
    pub fn onresourcetimingbufferfull(&self) -> JsValue {
        match self.absent {}
    }

    /// `Performance.onresourcetimingbufferfull`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onresourcetimingbufferfull"))]
    pub fn set_onresourcetimingbufferfull(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `PerformanceResourceTiming`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceResourceTiming).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "PerformanceResourceTiming"))]
pub struct PerformanceResourceTiming {
    pub(in crate::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceResourceTiming {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceResourceTiming {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceResourceTiming {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceResourceTiming {}

impl Handle for PerformanceResourceTiming {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceResourceTiming {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PerformanceResourceTiming"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceResourceTiming {
    /// `PerformanceResourceTiming.initiatorType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "initiatorType"))]
    pub fn initiator_type(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.deliveryType`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.deliveryType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "deliveryType"))]
    pub fn delivery_type(
        &self,
        feature: crate::features::PerformanceResourceTimingDeliveryType,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.nextHopProtocol`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "nextHopProtocol"))]
    pub fn next_hop_protocol(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.workerStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "workerStart"))]
    pub fn worker_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.redirectStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "redirectStart"))]
    pub fn redirect_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.redirectEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "redirectEnd"))]
    pub fn redirect_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.fetchStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "fetchStart"))]
    pub fn fetch_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.domainLookupStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "domainLookupStart"))]
    pub fn domain_lookup_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.domainLookupEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "domainLookupEnd"))]
    pub fn domain_lookup_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.connectStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "connectStart"))]
    pub fn connect_start(&self) -> f64 {
        match self.absent {}
    }
}
