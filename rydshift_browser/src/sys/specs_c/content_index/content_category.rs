// What `content-index` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `ContentCategory`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ContentCategory {
    #[cfg_attr(rydshift, rydshift::host(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift::host(value = "homepage"))]
    Homepage,
    #[cfg_attr(rydshift, rydshift::host(value = "article"))]
    Article,
    #[cfg_attr(rydshift, rydshift::host(value = "video"))]
    Video,
    #[cfg_attr(rydshift, rydshift::host(value = "audio"))]
    Audio,
}
