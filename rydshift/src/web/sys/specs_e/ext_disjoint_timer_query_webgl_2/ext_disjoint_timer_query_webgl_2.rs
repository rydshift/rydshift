// What `EXT_disjoint_timer_query_webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_disjoint_timer_query_webgl2`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_disjoint_timer_query_webgl2).
/// Shipped by Blink, not by every engine (browser-compat-data `api.EXT_disjoint_timer_query_webgl2`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "EXT_disjoint_timer_query_webgl2")
)]
pub struct ExtDisjointTimerQueryWebgl2 {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtDisjointTimerQueryWebgl2 {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtDisjointTimerQueryWebgl2 {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtDisjointTimerQueryWebgl2 {}

impl Handle for ExtDisjointTimerQueryWebgl2 {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl ExtDisjointTimerQueryWebgl2 {
    /// `EXT_disjoint_timer_query_webgl2.queryCounterEXT`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EXT_disjoint_timer_query_webgl2.queryCounterEXT`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "queryCounterEXT"))]
    pub fn query_counter_ext(&self, query: &WebGlQuery, target: u32) {
        let _ = (query, target);
        match self.absent {}
    }
}

impl ExtDisjointTimerQueryWebgl2 {
    /// `EXT_disjoint_timer_query_webgl2.QUERY_COUNTER_BITS_EXT`.
    pub const QUERY_COUNTER_BITS_EXT: u32 = 0x8864;

    /// `EXT_disjoint_timer_query_webgl2.TIME_ELAPSED_EXT`.
    pub const TIME_ELAPSED_EXT: u32 = 0x88BF;

    /// `EXT_disjoint_timer_query_webgl2.TIMESTAMP_EXT`.
    pub const TIMESTAMP_EXT: u32 = 0x8E28;

    /// `EXT_disjoint_timer_query_webgl2.GPU_DISJOINT_EXT`.
    pub const GPU_DISJOINT_EXT: u32 = 0x8FBB;
}
