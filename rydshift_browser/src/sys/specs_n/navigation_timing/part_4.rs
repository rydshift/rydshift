// What `navigation-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PerformanceNavigation {
    /// `PerformanceNavigation.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceNavigation.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> u16 {
        match self.absent {}
    }

    /// `PerformanceNavigation.redirectCount`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceNavigation.redirectCount`).
    #[cfg_attr(rydshift, rydshift::host(getter = "redirectCount"))]
    pub fn redirect_count(&self) -> u16 {
        match self.absent {}
    }

    /// `PerformanceNavigation.toJSON`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceNavigation.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self, feature: crate::features::PerformanceNavigationToJson) -> JsValue {
        let _ = feature;
        match self.absent {}
    }
}

impl PerformanceNavigation {
    /// `PerformanceNavigation.TYPE_NAVIGATE`.
    pub const TYPE_NAVIGATE: u16 = 0;

    /// `PerformanceNavigation.TYPE_RELOAD`.
    pub const TYPE_RELOAD: u16 = 1;

    /// `PerformanceNavigation.TYPE_BACK_FORWARD`.
    pub const TYPE_BACK_FORWARD: u16 = 2;

    /// `PerformanceNavigation.TYPE_RESERVED`.
    pub const TYPE_RESERVED: u16 = 255;
}

/// The enumeration `NavigationTimingType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NavigationTimingType {
    #[cfg_attr(rydshift, rydshift::host(value = "navigate"))]
    Navigate,
    #[cfg_attr(rydshift, rydshift::host(value = "reload"))]
    Reload,
    #[cfg_attr(rydshift, rydshift::host(value = "back_forward"))]
    BackForward,
}

/// The enumeration `PerformanceTimingConfidenceValue`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PerformanceTimingConfidenceValue {
    #[cfg_attr(rydshift, rydshift::host(value = "high"))]
    High,
    #[cfg_attr(rydshift, rydshift::host(value = "low"))]
    Low,
}
