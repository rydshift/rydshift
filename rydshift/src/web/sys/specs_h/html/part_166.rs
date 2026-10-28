// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WorkerNavigator {
    /// `WorkerNavigator.appCodeName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "appCodeName", throws))]
    pub fn app_code_name(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `WorkerNavigator.appName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "appName"))]
    pub fn app_name(&self) -> String {
        match self.absent {}
    }

    /// `WorkerNavigator.appVersion`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "appVersion"))]
    pub fn app_version(&self) -> String {
        match self.absent {}
    }

    /// `WorkerNavigator.platform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "platform", throws))]
    pub fn platform(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `WorkerNavigator.product`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "product"))]
    pub fn product(&self) -> String {
        match self.absent {}
    }

    /// `WorkerNavigator.userAgent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "userAgent", throws))]
    pub fn user_agent(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `WorkerNavigator.language`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "language"))]
    pub fn language(&self) -> String {
        match self.absent {}
    }

    /// `WorkerNavigator.languages`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "languages"))]
    pub fn languages(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `WorkerNavigator.onLine`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onLine"))]
    pub fn on_line(&self) -> bool {
        match self.absent {}
    }

    /// `WorkerNavigator.hardwareConcurrency`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hardwareConcurrency"))]
    pub fn hardware_concurrency(&self) -> u64 {
        match self.absent {}
    }
}

/// `WorkerLocation`: [MDN](https://developer.mozilla.org/docs/Web/API/WorkerLocation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WorkerLocation"))]
pub struct WorkerLocation {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WorkerLocation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WorkerLocation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WorkerLocation {}

impl Handle for WorkerLocation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WorkerLocation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WorkerLocation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WorkerLocation {
    /// `WorkerLocation.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> String {
        match self.absent {}
    }

    /// `WorkerLocation.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `WorkerLocation.protocol`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "protocol"))]
    pub fn protocol(&self) -> String {
        match self.absent {}
    }

    /// `WorkerLocation.host`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "host"))]
    pub fn host(&self) -> String {
        match self.absent {}
    }

    /// `WorkerLocation.hostname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hostname"))]
    pub fn hostname(&self) -> String {
        match self.absent {}
    }

    /// `WorkerLocation.port`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port"))]
    pub fn port(&self) -> String {
        match self.absent {}
    }

    /// `WorkerLocation.pathname`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pathname"))]
    pub fn pathname(&self) -> String {
        match self.absent {}
    }

    /// `WorkerLocation.search`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "search"))]
    pub fn search(&self) -> String {
        match self.absent {}
    }

    /// `WorkerLocation.hash`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hash"))]
    pub fn hash(&self) -> String {
        match self.absent {}
    }
}

/// `Worklet`: [MDN](https://developer.mozilla.org/docs/Web/API/Worklet).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Worklet"))]
pub struct Worklet {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Worklet {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Worklet {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Worklet {}

impl Handle for Worklet {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Worklet {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Worklet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
