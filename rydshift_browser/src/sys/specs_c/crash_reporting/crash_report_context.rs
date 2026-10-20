// What `crash-reporting` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CrashReportContext`: [MDN](https://developer.mozilla.org/docs/Web/API/CrashReportContext).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CrashReportContext`).
#[cfg_attr(rydshift, rydshift::host(interface = "CrashReportContext"))]
pub struct CrashReportContext {
    pub(in crate::sys) absent: Absent,
}

impl Clone for CrashReportContext {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CrashReportContext {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CrashReportContext {}

impl Handle for CrashReportContext {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CrashReportContext {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CrashReportContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CrashReportContext {
    /// `CrashReportContext.initialize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CrashReportContext.initialize`).
    #[cfg_attr(rydshift, rydshift::host(method = "initialize", throws, promise))]
    pub fn initialize(&self, length: u64) -> Promised<Result<(), JsError>> {
        let _ = length;
        match self.absent {}
    }

    /// `CrashReportContext.set`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CrashReportContext.set`).
    #[cfg_attr(rydshift, rydshift::host(method = "set", throws))]
    pub fn set(&self, key: &str, value: &str) -> Result<(), CrashReportContextSetError> {
        let _ = (key, value);
        match self.absent {}
    }

    /// `CrashReportContext.delete`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CrashReportContext.delete`).
    #[cfg_attr(rydshift, rydshift::host(method = "delete", throws))]
    pub fn delete(&self, key: &str) -> Result<(), CrashReportContextDeleteError> {
        let _ = key;
        match self.absent {}
    }
}

impl Window {
    /// `Window.crashReport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.crashReport`).
    #[cfg_attr(rydshift, rydshift::host(getter = "crashReport"))]
    pub fn crash_report(&self, feature: crate::features::WindowCrashReport) -> CrashReportContext {
        let _ = feature;
        match self.absent {}
    }
}
