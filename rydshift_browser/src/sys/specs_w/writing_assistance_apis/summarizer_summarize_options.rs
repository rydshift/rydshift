// What `writing-assistance-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `SummarizerSummarizeOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct SummarizerSummarizeOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift::web(member = "context"))]
    pub context: Option<String>,
}

/// The enumeration `SummarizerType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerType {
    #[cfg_attr(rydshift, rydshift::web(value = "tldr"))]
    Tldr,
    #[cfg_attr(rydshift, rydshift::web(value = "teaser"))]
    Teaser,
    #[cfg_attr(rydshift, rydshift::web(value = "key-points"))]
    KeyPoints,
    #[cfg_attr(rydshift, rydshift::web(value = "headline"))]
    Headline,
}

/// The enumeration `SummarizerFormat`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerFormat {
    #[cfg_attr(rydshift, rydshift::web(value = "plain-text"))]
    PlainText,
    #[cfg_attr(rydshift, rydshift::web(value = "markdown"))]
    Markdown,
}

/// The enumeration `SummarizerLength`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerLength {
    #[cfg_attr(rydshift, rydshift::web(value = "short"))]
    Short,
    #[cfg_attr(rydshift, rydshift::web(value = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift::web(value = "long"))]
    Long,
}

/// The enumeration `PerformancePreference`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PerformancePreference {
    #[cfg_attr(rydshift, rydshift::web(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::web(value = "speed"))]
    Speed,
    #[cfg_attr(rydshift, rydshift::web(value = "capability"))]
    Capability,
}
