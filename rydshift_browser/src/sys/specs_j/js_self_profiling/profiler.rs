// What `js-self-profiling` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Profiler`: [MDN](https://developer.mozilla.org/docs/Web/API/Profiler).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler`).
#[cfg_attr(rydshift, rydshift::host(interface = "Profiler"))]
pub struct Profiler {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for Profiler {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Profiler {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Profiler {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Profiler {}

impl Handle for Profiler {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Profiler {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Profiler"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Profiler {
    /// `Profiler.sampleInterval`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler.sampleInterval`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sampleInterval"))]
    pub fn sample_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `Profiler.stopped`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler.stopped`).
    #[cfg_attr(rydshift, rydshift::host(getter = "stopped"))]
    pub fn stopped(&self) -> bool {
        match self.absent {}
    }

    /// `new Profiler(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler.Profiler`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "Profiler"))]
    pub fn new(
        scope: &Global,
        feature: crate::features::Profiler,
        options: &ProfilerInitOptions,
    ) -> Profiler {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `Profiler.stop`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler.stop`).
    #[cfg_attr(rydshift, rydshift::host(method = "stop", throws, promise))]
    pub fn stop(&self) -> Promised<Result<ProfilerTrace, JsError>> {
        match self.absent {}
    }
}

/// The dictionary `ProfilerInitOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ProfilerInitOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "sampleInterval"))]
    pub sample_interval: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "maxBufferSize"))]
    pub max_buffer_size: u32,
}

/// The dictionary `ProfilerTrace`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ProfilerTrace {
    #[cfg_attr(rydshift, rydshift::host(member = "resources"))]
    pub resources: Vec<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "frames"))]
    pub frames: Vec<ProfilerFrame>,
    #[cfg_attr(rydshift, rydshift::host(member = "stacks"))]
    pub stacks: Vec<ProfilerStack>,
    #[cfg_attr(rydshift, rydshift::host(member = "samples"))]
    pub samples: Vec<ProfilerSample>,
}

/// The dictionary `ProfilerFrame`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ProfilerFrame {
    #[cfg_attr(rydshift, rydshift::host(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift::host(member = "resourceId"))]
    pub resource_id: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "line"))]
    pub line: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "column"))]
    pub column: Option<u64>,
}

/// The dictionary `ProfilerStack`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ProfilerStack {
    #[cfg_attr(rydshift, rydshift::host(member = "parentId"))]
    pub parent_id: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "frameId"))]
    pub frame_id: u64,
}

/// The dictionary `ProfilerSample`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct ProfilerSample {
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "stackId"))]
    pub stack_id: Option<u64>,
}
