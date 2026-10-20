// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `ReadyState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReadyState {
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift::host(value = "open"))]
    Open,
    #[cfg_attr(rydshift, rydshift::host(value = "ended"))]
    Ended,
}

/// The enumeration `EndOfStreamError`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EndOfStreamError {
    #[cfg_attr(rydshift, rydshift::host(value = "network"))]
    Network,
    #[cfg_attr(rydshift, rydshift::host(value = "decode"))]
    Decode,
}

/// The enumeration `AppendMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AppendMode {
    #[cfg_attr(rydshift, rydshift::host(value = "segments"))]
    Segments,
    #[cfg_attr(rydshift, rydshift::host(value = "sequence"))]
    Sequence,
}

/// The dictionary `BufferedChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct BufferedChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "addedRanges"))]
    pub added_ranges: Option<TimeRanges>,
    #[cfg_attr(rydshift, rydshift::host(member = "removedRanges"))]
    pub removed_ranges: Option<TimeRanges>,
}
