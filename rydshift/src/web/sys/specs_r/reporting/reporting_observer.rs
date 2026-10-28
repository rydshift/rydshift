// What `reporting` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ReportingObserver`: [MDN](https://developer.mozilla.org/docs/Web/API/ReportingObserver).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReportingObserver`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ReportingObserver"))]
pub struct ReportingObserver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ReportingObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ReportingObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ReportingObserver {}

impl Handle for ReportingObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ReportingObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ReportingObserver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ReportingObserver {
    /// `new ReportingObserver(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReportingObserver.ReportingObserver`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ReportingObserver"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::ReportingObserver,
        callback: &JsFunction,
    ) -> ReportingObserver {
        let _ = (feature, callback);
        match scope.absent {}
    }

    /// `new ReportingObserver(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReportingObserver.ReportingObserver`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ReportingObserver"))]
    pub fn new_with_options(
        scope: &Global,
        feature: crate::web::sys::features::ReportingObserver,
        callback: &JsFunction,
        options: &ReportingObserverOptions,
    ) -> ReportingObserver {
        let _ = (feature, callback, options);
        match scope.absent {}
    }

    /// `ReportingObserver.observe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReportingObserver.observe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe"))]
    pub fn observe(&self) {
        match self.absent {}
    }

    /// `ReportingObserver.disconnect`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReportingObserver.disconnect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect"))]
    pub fn disconnect(&self) {
        match self.absent {}
    }

    /// `ReportingObserver.takeRecords`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReportingObserver.takeRecords`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "takeRecords"))]
    pub fn take_records(&self) -> Vec<Report> {
        match self.absent {}
    }
}

/// The dictionary `ReportingObserverOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ReportingObserverOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "types"))]
    pub types: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "buffered"))]
    pub buffered: Option<bool>,
}

/// The dictionary `Report`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct Report {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "url"))]
    pub url: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "body"))]
    pub body: Option<Option<ReportBody>>,
}

/// The dictionary `ReportBody`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ReportBody {}
