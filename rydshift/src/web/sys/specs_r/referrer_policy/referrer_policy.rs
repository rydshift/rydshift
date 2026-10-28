// What `referrer-policy` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `ReferrerPolicy`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReferrerPolicy {
    #[cfg_attr(rydshift, rydshift_tool::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "no-referrer"))]
    NoReferrer,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "no-referrer-when-downgrade"))]
    NoReferrerWhenDowngrade,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "same-origin"))]
    SameOrigin,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "origin"))]
    Origin,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "strict-origin"))]
    StrictOrigin,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "origin-when-cross-origin"))]
    OriginWhenCrossOrigin,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "strict-origin-when-cross-origin")
    )]
    StrictOriginWhenCrossOrigin,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unsafe-url"))]
    UnsafeUrl,
}
