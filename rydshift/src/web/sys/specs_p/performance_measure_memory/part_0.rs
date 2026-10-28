// What `performance-measure-memory` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Performance {
    /// `Performance.measureUserAgentSpecificMemory`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Performance.measureUserAgentSpecificMemory`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureUserAgentSpecificMemory", throws, promise)
    )]
    pub fn measure_user_agent_specific_memory(
        &self,
        feature: crate::web::sys::features::PerformanceMeasureUserAgentSpecificMemory,
    ) -> Promised<Result<MemoryMeasurement, JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `MemoryMeasurement`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MemoryMeasurement {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytes"))]
    pub bytes: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "breakdown"))]
    pub breakdown: Option<Vec<MemoryBreakdownEntry>>,
}

/// The dictionary `MemoryBreakdownEntry`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MemoryBreakdownEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytes"))]
    pub bytes: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "attribution"))]
    pub attribution: Option<Vec<MemoryAttribution>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "types"))]
    pub types: Option<Vec<String>>,
}

/// The dictionary `MemoryAttribution`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MemoryAttribution {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "url"))]
    pub url: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "container"))]
    pub container: Option<MemoryAttributionContainer>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "scope"))]
    pub scope: Option<String>,
}

/// The dictionary `MemoryAttributionContainer`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MemoryAttributionContainer {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "src"))]
    pub src: Option<String>,
}
