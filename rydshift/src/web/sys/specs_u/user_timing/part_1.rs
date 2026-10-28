// What `user-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PerformanceMeasure {
    /// `PerformanceMeasure.detail`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detail"))]
    pub fn detail(&self) -> JsValue {
        match self.absent {}
    }
}

/// The dictionary `PerformanceMarkOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PerformanceMarkOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "detail"))]
    pub detail: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "startTime"))]
    pub start_time: Option<f64>,
}

/// The dictionary `PerformanceMeasureOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PerformanceMeasureOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "detail"))]
    pub detail: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "start"))]
    pub start: Option<StringOrDomHighResTimeStamp>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "duration"))]
    pub duration: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "end"))]
    pub end: Option<StringOrDomHighResTimeStamp>,
}
