// What `compute-pressure` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PressureObserver`: [MDN](https://developer.mozilla.org/docs/Web/API/PressureObserver).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PressureObserver"))]
pub struct PressureObserver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PressureObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PressureObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PressureObserver {}

impl Handle for PressureObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PressureObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PressureObserver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PressureObserver {
    /// `new PressureObserver(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver.PressureObserver`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PressureObserver"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::PressureObserver,
        callback: &JsFunction,
    ) -> PressureObserver {
        let _ = (feature, callback);
        match scope.absent {}
    }

    /// `PressureObserver.observe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver.observe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe", throws, promise))]
    pub fn observe(&self, source: PressureSource) -> Promised<Result<(), JsError>> {
        let _ = source;
        match self.absent {}
    }

    /// `PressureObserver.observe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver.observe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "observe", throws, promise))]
    pub fn observe_with_options(
        &self,
        source: PressureSource,
        options: &PressureObserverOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (source, options);
        match self.absent {}
    }

    /// `PressureObserver.unobserve`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver.unobserve`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unobserve", throws))]
    pub fn unobserve(&self, source: PressureSource) -> Result<(), NotSupportedError> {
        let _ = source;
        match self.absent {}
    }

    /// `PressureObserver.disconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver.disconnect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect"))]
    pub fn disconnect(&self) {
        match self.absent {}
    }

    /// `PressureObserver.takeRecords`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver.takeRecords`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "takeRecords"))]
    pub fn take_records(&self) -> Vec<PressureRecord> {
        match self.absent {}
    }

    /// `PressureObserver.knownSources`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver.knownSources_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_getter = "PressureObserver.knownSources")
    )]
    pub fn known_sources(
        scope: &Global,
        feature: crate::web::sys::features::PressureObserver,
    ) -> Vec<PressureSource> {
        let _ = feature;
        match scope.absent {}
    }
}

/// `PressureRecord`: [MDN](https://developer.mozilla.org/docs/Web/API/PressureRecord).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PressureRecord`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PressureRecord"))]
pub struct PressureRecord {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PressureRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PressureRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PressureRecord {}

impl Handle for PressureRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PressureRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PressureRecord"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PressureRecord {
    /// `PressureRecord.source`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureRecord.source`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "source"))]
    pub fn source(&self) -> PressureSource {
        match self.absent {}
    }

    /// `PressureRecord.state`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureRecord.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> PressureState {
        match self.absent {}
    }

    /// `PressureRecord.time`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureRecord.time`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "time"))]
    pub fn time(&self) -> f64 {
        match self.absent {}
    }

    /// `PressureRecord.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PressureRecord.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// The enumeration `PressureSource`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PressureSource {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "cpu"))]
    Cpu,
}

/// The dictionary `PressureObserverOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PressureObserverOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleInterval"))]
    pub sample_interval: Option<u32>,
}
