// What `scroll-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `ViewTimelineOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct ViewTimelineOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "subject"))]
    pub subject: Element,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "axis"))]
    pub axis: Option<ScrollAxis>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inset"))]
    pub inset: Option<StringOrValueSequence>,
}
