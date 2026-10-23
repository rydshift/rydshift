// What `writing-assistance-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `SummarizerSummarizeOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SummarizerSummarizeOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift::host(member = "context"))]
    pub context: Option<String>,
}

/// The enumeration `SummarizerType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerType {
    #[cfg_attr(rydshift, rydshift::host(value = "tldr"))]
    Tldr,
    #[cfg_attr(rydshift, rydshift::host(value = "teaser"))]
    Teaser,
    #[cfg_attr(rydshift, rydshift::host(value = "key-points"))]
    KeyPoints,
    #[cfg_attr(rydshift, rydshift::host(value = "headline"))]
    Headline,
}

/// The enumeration `SummarizerFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "plain-text"))]
    PlainText,
    #[cfg_attr(rydshift, rydshift::host(value = "markdown"))]
    Markdown,
}

/// The enumeration `SummarizerLength`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerLength {
    #[cfg_attr(rydshift, rydshift::host(value = "short"))]
    Short,
    #[cfg_attr(rydshift, rydshift::host(value = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift::host(value = "long"))]
    Long,
}

/// The enumeration `PerformancePreference`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PerformancePreference {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift::host(value = "speed"))]
    Speed,
    #[cfg_attr(rydshift, rydshift::host(value = "capability"))]
    Capability,
}
