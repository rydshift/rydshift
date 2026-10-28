// What `writing-assistance-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `SummarizerSummarizeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SummarizerSummarizeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "context"))]
    pub context: Option<String>,
}

/// The enumeration `SummarizerType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "tldr"))]
    Tldr,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "teaser"))]
    Teaser,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "key-points"))]
    KeyPoints,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "headline"))]
    Headline,
}

/// The enumeration `SummarizerFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "plain-text"))]
    PlainText,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "markdown"))]
    Markdown,
}

/// The enumeration `SummarizerLength`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SummarizerLength {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "short"))]
    Short,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "long"))]
    Long,
}

/// The enumeration `PerformancePreference`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PerformancePreference {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "speed"))]
    Speed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "capability"))]
    Capability,
}
