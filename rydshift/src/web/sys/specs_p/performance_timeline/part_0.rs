// What `performance-timeline` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Performance {
    /// `Performance.getEntries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getEntries"))]
    pub fn get_entries(&self) -> Vec<PerformanceEntry> {
        match self.absent {}
    }

    /// `Performance.getEntriesByType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getEntriesByType"))]
    pub fn get_entries_by_type(&self, type_: &str) -> Vec<PerformanceEntry> {
        let _ = type_;
        match self.absent {}
    }

    /// `Performance.getEntriesByName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getEntriesByName"))]
    pub fn get_entries_by_name(&self, name: &str) -> Vec<PerformanceEntry> {
        let _ = name;
        match self.absent {}
    }

    /// `Performance.getEntriesByName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getEntriesByName"))]
    pub fn get_entries_by_name_with_type(&self, name: &str, type_: &str) -> Vec<PerformanceEntry> {
        let _ = (name, type_);
        match self.absent {}
    }
}

/// `PerformanceEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceEntry).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceEntry"))]
pub struct PerformanceEntry {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PerformanceEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceEntry {}

impl Handle for PerformanceEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceEntry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceEntry {
    /// `PerformanceEntry.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceEntry.entryType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "entryType"))]
    pub fn entry_type(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceEntry.startTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startTime"))]
    pub fn start_time(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceEntry.duration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceEntry.navigationId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceEntry.navigationId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigationId"))]
    pub fn navigation_id(
        &self,
        feature: crate::web::sys::features::PerformanceEntryNavigationId,
    ) -> u64 {
        let _ = feature;
        match self.absent {}
    }

    /// `PerformanceEntry.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `PerformanceObserver`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceObserver).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceObserver"))]
pub struct PerformanceObserver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PerformanceObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceObserver {}

impl Handle for PerformanceObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceObserver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceObserver {
    /// `new PerformanceObserver(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PerformanceObserver", throws)
    )]
    pub fn new(scope: &Global, callback: &JsFunction) -> Result<PerformanceObserver, JsError> {
        let _ = callback;
        match scope.absent {}
    }

    /// `PerformanceObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe"))]
    pub fn observe(&self) {
        match self.absent {}
    }

    /// `PerformanceObserver.observe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe"))]
    pub fn observe_with_options(&self, options: &PerformanceObserverInit) {
        let _ = options;
        match self.absent {}
    }

    /// `PerformanceObserver.disconnect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect"))]
    pub fn disconnect(&self) {
        match self.absent {}
    }

    /// `PerformanceObserver.takeRecords`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "takeRecords"))]
    pub fn take_records(&self) -> Vec<PerformanceEntry> {
        match self.absent {}
    }

    /// `PerformanceObserver.supportedEntryTypes`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_getter = "PerformanceObserver.supportedEntryTypes")
    )]
    pub fn supported_entry_types(scope: &Global) -> Vec<String> {
        match scope.absent {}
    }
}
