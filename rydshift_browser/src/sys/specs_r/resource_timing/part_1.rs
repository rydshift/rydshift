// What `resource-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PerformanceResourceTiming {
    /// `PerformanceResourceTiming.connectEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "connectEnd"))]
    pub fn connect_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.secureConnectionStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "secureConnectionStart"))]
    pub fn secure_connection_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.requestStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "requestStart"))]
    pub fn request_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.finalResponseHeadersStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.finalResponseHeadersStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "finalResponseHeadersStart"))]
    pub fn final_response_headers_start(
        &self,
        feature: crate::features::PerformanceResourceTimingFinalResponseHeadersStart,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.firstInterimResponseStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.firstInterimResponseStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "firstInterimResponseStart"))]
    pub fn first_interim_response_start(
        &self,
        feature: crate::features::PerformanceResourceTimingFirstInterimResponseStart,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.responseStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "responseStart"))]
    pub fn response_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.responseEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "responseEnd"))]
    pub fn response_end(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.workerRouterEvaluationStart`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerRouterEvaluationStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "workerRouterEvaluationStart"))]
    pub fn worker_router_evaluation_start(
        &self,
        feature: crate::features::PerformanceResourceTimingWorkerRouterEvaluationStart,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.workerCacheLookupStart`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerCacheLookupStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "workerCacheLookupStart"))]
    pub fn worker_cache_lookup_start(
        &self,
        feature: crate::features::PerformanceResourceTimingWorkerCacheLookupStart,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.workerMatchedRouterSource`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerMatchedRouterSource`).
    #[cfg_attr(rydshift, rydshift::host(getter = "workerMatchedRouterSource"))]
    pub fn worker_matched_router_source(
        &self,
        feature: crate::features::PerformanceResourceTimingWorkerMatchedRouterSource,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }
}

impl PerformanceResourceTiming {
    /// `PerformanceResourceTiming.workerFinalRouterSource`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerFinalRouterSource`).
    #[cfg_attr(rydshift, rydshift::host(getter = "workerFinalRouterSource"))]
    pub fn worker_final_router_source(
        &self,
        feature: crate::features::PerformanceResourceTimingWorkerFinalRouterSource,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.transferSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "transferSize"))]
    pub fn transfer_size(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.encodedBodySize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "encodedBodySize"))]
    pub fn encoded_body_size(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.decodedBodySize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "decodedBodySize"))]
    pub fn decoded_body_size(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceResourceTiming.responseStatus`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformanceResourceTiming.responseStatus`).
    #[cfg_attr(rydshift, rydshift::host(getter = "responseStatus"))]
    pub fn response_status(
        &self,
        feature: crate::features::PerformanceResourceTimingResponseStatus,
    ) -> u16 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.renderBlockingStatus`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceResourceTiming.renderBlockingStatus`).
    #[cfg_attr(rydshift, rydshift::host(getter = "renderBlockingStatus"))]
    pub fn render_blocking_status(
        &self,
        feature: crate::features::PerformanceResourceTimingRenderBlockingStatus,
    ) -> RenderBlockingStatusType {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.contentType`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformanceResourceTiming.contentType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "contentType"))]
    pub fn content_type(
        &self,
        feature: crate::features::PerformanceResourceTimingContentType,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.contentEncoding`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceResourceTiming.contentEncoding`).
    #[cfg_attr(rydshift, rydshift::host(getter = "contentEncoding"))]
    pub fn content_encoding(
        &self,
        feature: crate::features::PerformanceResourceTimingContentEncoding,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceResourceTiming.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// The enumeration `RenderBlockingStatusType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RenderBlockingStatusType {
    #[cfg_attr(rydshift, rydshift::host(value = "blocking"))]
    Blocking,
    #[cfg_attr(rydshift, rydshift::host(value = "non-blocking"))]
    NonBlocking,
}
