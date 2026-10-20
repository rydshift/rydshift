// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CustomStateSet {
    /// `CustomStateSet.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet.size`).
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `CustomStateSet.has`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet.has`).
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, value: &str) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `CustomStateSet.values`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet.values`).
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `CustomStateSet.add`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet.add`).
    #[cfg_attr(rydshift, rydshift::host(method = "add"))]
    pub fn add(&self, value: &str) -> CustomStateSet {
        let _ = value;
        match self.absent {}
    }

    /// `CustomStateSet.delete`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet.delete`).
    #[cfg_attr(rydshift, rydshift::host(method = "delete"))]
    pub fn delete(&self, value: &str) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `CustomStateSet.clear`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet.clear`).
    #[cfg_attr(rydshift, rydshift::host(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }
}

/// `VisibilityStateEntry`: [MDN](https://developer.mozilla.org/docs/Web/API/VisibilityStateEntry).
/// Shipped by Blink, not by every engine (browser-compat-data `api.VisibilityStateEntry`).
#[cfg_attr(rydshift, rydshift::host(interface = "VisibilityStateEntry"))]
pub struct VisibilityStateEntry {
    pub(in crate::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for VisibilityStateEntry {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for VisibilityStateEntry {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VisibilityStateEntry {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VisibilityStateEntry {}

impl Handle for VisibilityStateEntry {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VisibilityStateEntry {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VisibilityStateEntry"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VisibilityStateEntry {
    /// `VisibilityStateEntry.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VisibilityStateEntry.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `VisibilityStateEntry.entryType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VisibilityStateEntry.entryType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "entryType"))]
    pub fn entry_type(&self) -> String {
        match self.absent {}
    }

    /// `VisibilityStateEntry.startTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VisibilityStateEntry.startTime`).
    #[cfg_attr(rydshift, rydshift::host(getter = "startTime"))]
    pub fn start_time(&self) -> f64 {
        match self.absent {}
    }

    /// `VisibilityStateEntry.duration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VisibilityStateEntry.duration`).
    #[cfg_attr(rydshift, rydshift::host(getter = "duration"))]
    pub fn duration(&self) -> u32 {
        match self.absent {}
    }
}

/// `UserActivation`: [MDN](https://developer.mozilla.org/docs/Web/API/UserActivation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "UserActivation"))]
pub struct UserActivation {
    pub(in crate::sys) absent: Absent,
}

impl Clone for UserActivation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UserActivation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UserActivation {}

impl Handle for UserActivation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UserActivation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "UserActivation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UserActivation {
    /// `UserActivation.hasBeenActive`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "hasBeenActive"))]
    pub fn has_been_active(&self) -> bool {
        match self.absent {}
    }

    /// `UserActivation.isActive`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }
}
