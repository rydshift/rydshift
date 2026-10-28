// What `web-animations-2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `TimelineRangeOffset`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TimelineRangeOffset {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rangeName"))]
    pub range_name: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offset"))]
    pub offset: Option<CssNumericValue>,
}
