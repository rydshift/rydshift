// What `content-index` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `ContentCategory`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ContentCategory {
    #[cfg_attr(rydshift, rydshift_tool::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "homepage"))]
    Homepage,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "article"))]
    Article,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "video"))]
    Video,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "audio"))]
    Audio,
}
