// What `performance-timeline` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PerformanceObserverEntryList`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceObserverEntryList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "PerformanceObserverEntryList"))]
pub struct PerformanceObserverEntryList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for PerformanceObserverEntryList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceObserverEntryList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceObserverEntryList {}

impl Handle for PerformanceObserverEntryList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceObserverEntryList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PerformanceObserverEntryList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceObserverEntryList {
    /// `PerformanceObserverEntryList.getEntries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getEntries"))]
    pub fn get_entries(&self) -> Vec<PerformanceEntry> {
        match self.absent {}
    }

    /// `PerformanceObserverEntryList.getEntriesByType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getEntriesByType"))]
    pub fn get_entries_by_type(&self, type_: &str) -> Vec<PerformanceEntry> {
        let _ = type_;
        match self.absent {}
    }

    /// `PerformanceObserverEntryList.getEntriesByName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getEntriesByName"))]
    pub fn get_entries_by_name(&self, name: &str) -> Vec<PerformanceEntry> {
        let _ = name;
        match self.absent {}
    }

    /// `PerformanceObserverEntryList.getEntriesByName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getEntriesByName"))]
    pub fn get_entries_by_name_with_type(&self, name: &str, type_: &str) -> Vec<PerformanceEntry> {
        let _ = (name, type_);
        match self.absent {}
    }
}

/// The dictionary `PerformanceObserverInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PerformanceObserverInit {
    #[cfg_attr(rydshift, rydshift::host(member = "entryTypes"))]
    pub entry_types: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "buffered"))]
    pub buffered: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "durationThreshold"))]
    pub duration_threshold: Option<f64>,
}
