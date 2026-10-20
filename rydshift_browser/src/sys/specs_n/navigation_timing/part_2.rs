// What `navigation-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PerformanceTiming {
    /// `PerformanceTiming.navigationStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.navigationStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "navigationStart"))]
    pub fn navigation_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.unloadEventStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.unloadEventStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "unloadEventStart"))]
    pub fn unload_event_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.unloadEventEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.unloadEventEnd`).
    #[cfg_attr(rydshift, rydshift::host(getter = "unloadEventEnd"))]
    pub fn unload_event_end(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.redirectStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.redirectStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "redirectStart"))]
    pub fn redirect_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.redirectEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.redirectEnd`).
    #[cfg_attr(rydshift, rydshift::host(getter = "redirectEnd"))]
    pub fn redirect_end(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.fetchStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.fetchStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "fetchStart"))]
    pub fn fetch_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.domainLookupStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.domainLookupStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "domainLookupStart"))]
    pub fn domain_lookup_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.domainLookupEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.domainLookupEnd`).
    #[cfg_attr(rydshift, rydshift::host(getter = "domainLookupEnd"))]
    pub fn domain_lookup_end(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.connectStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.connectStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "connectStart"))]
    pub fn connect_start(&self) -> u64 {
        match self.absent {}
    }

    /// `PerformanceTiming.connectEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceTiming.connectEnd`).
    #[cfg_attr(rydshift, rydshift::host(getter = "connectEnd"))]
    pub fn connect_end(&self) -> u64 {
        match self.absent {}
    }
}
