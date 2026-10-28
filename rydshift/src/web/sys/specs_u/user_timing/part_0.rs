// What `user-timing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Performance {
    /// `Performance.mark`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "mark", throws))]
    pub fn mark(&self, mark_name: &str) -> Result<PerformanceMark, JsError> {
        let _ = mark_name;
        match self.absent {}
    }

    /// `Performance.mark`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "mark", throws))]
    pub fn mark_with_mark_options(
        &self,
        mark_name: &str,
        mark_options: &PerformanceMarkOptions,
    ) -> Result<PerformanceMark, JsError> {
        let _ = (mark_name, mark_options);
        match self.absent {}
    }

    /// `Performance.clearMarks`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearMarks"))]
    pub fn clear_marks(&self) {
        match self.absent {}
    }

    /// `Performance.clearMarks`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearMarks"))]
    pub fn clear_marks_with_mark_name(&self, mark_name: &str) {
        let _ = mark_name;
        match self.absent {}
    }

    /// `Performance.measure`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "measure", throws))]
    pub fn measure(&self, measure_name: &str) -> Result<PerformanceMeasure, JsError> {
        let _ = measure_name;
        match self.absent {}
    }

    /// `Performance.measure`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "measure", throws))]
    pub fn measure_with_start_or_measure_options(
        &self,
        measure_name: &str,
        start_or_measure_options: StringOrPerformanceMeasureOptions,
    ) -> Result<PerformanceMeasure, JsError> {
        let _ = (measure_name, start_or_measure_options);
        match self.absent {}
    }

    /// `Performance.measure`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "measure", throws))]
    pub fn measure_with_start_or_measure_options_and_end_mark(
        &self,
        measure_name: &str,
        start_or_measure_options: StringOrPerformanceMeasureOptions,
        end_mark: &str,
    ) -> Result<PerformanceMeasure, JsError> {
        let _ = (measure_name, start_or_measure_options, end_mark);
        match self.absent {}
    }

    /// `Performance.clearMeasures`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearMeasures"))]
    pub fn clear_measures(&self) {
        match self.absent {}
    }

    /// `Performance.clearMeasures`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearMeasures"))]
    pub fn clear_measures_with_measure_name(&self, measure_name: &str) {
        let _ = measure_name;
        match self.absent {}
    }
}

/// `PerformanceMark`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceMark).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceMark"))]
pub struct PerformanceMark {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceMark {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceMark {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceMark {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceMark {}

impl Handle for PerformanceMark {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceMark {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceMark"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PerformanceMark {
    /// `new PerformanceMark(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PerformanceMark", throws))]
    pub fn new(scope: &Global, mark_name: &str) -> Result<PerformanceMark, JsError> {
        let _ = mark_name;
        match scope.absent {}
    }

    /// `new PerformanceMark(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PerformanceMark", throws))]
    pub fn new_with_mark_options(
        scope: &Global,
        mark_name: &str,
        mark_options: &PerformanceMarkOptions,
    ) -> Result<PerformanceMark, JsError> {
        let _ = (mark_name, mark_options);
        match scope.absent {}
    }

    /// `PerformanceMark.detail`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detail"))]
    pub fn detail(&self) -> JsValue {
        match self.absent {}
    }
}

/// `PerformanceMeasure`: [MDN](https://developer.mozilla.org/docs/Web/API/PerformanceMeasure).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PerformanceMeasure"))]
pub struct PerformanceMeasure {
    pub(in crate::web::sys) parent: PerformanceEntry,
}

impl std::ops::Deref for PerformanceMeasure {
    type Target = PerformanceEntry;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &PerformanceEntry {
        &self.parent
    }
}

impl Clone for PerformanceMeasure {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PerformanceMeasure {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PerformanceMeasure {}

impl Handle for PerformanceMeasure {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PerformanceMeasure {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PerformanceMeasure"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
