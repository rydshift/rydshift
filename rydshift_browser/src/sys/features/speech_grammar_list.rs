// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `SpeechGrammarList`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechGrammarList {
    _detected: (),
}

impl SpeechGrammarList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SpeechGrammarList"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionPhrase`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionPhrase {
    _detected: (),
}

impl SpeechRecognitionPhrase {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SpeechRecognitionPhrase"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechSynthesisUtterance.onboundary`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SpeechSynthesisUtterance.boundary_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechSynthesisUtteranceOnboundary {
    _detected: (),
}

impl SpeechSynthesisUtteranceOnboundary {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SpeechSynthesisUtterance.onboundary")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageBucketManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StorageBucketManager {
    _detected: (),
}

impl StorageBucketManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StorageBucketManager"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageBucket`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StorageBucket {
    _detected: (),
}

impl StorageBucket {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StorageBucket"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReadableStream.from`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStream.from_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ReadableStreamFrom {
    _detected: (),
}

impl ReadableStreamFrom {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "ReadableStream.from"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReadableStreamBYOBReader`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ReadableStreamByobReader {
    _detected: (),
}

impl ReadableStreamByobReader {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ReadableStreamBYOBReader"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReadableByteStreamController`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ReadableByteStreamController {
    _detected: (),
}

impl ReadableByteStreamController {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "ReadableByteStreamController")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReadableStreamBYOBRequest`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBRequest`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ReadableStreamByobRequest {
    _detected: (),
}

impl ReadableStreamByobRequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ReadableStreamBYOBRequest"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TimeEvent`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TimeEvent {
    _detected: (),
}

impl TimeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TimeEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGPathElement.getPathSegmentAtLength`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGPathElement.getPathSegmentAtLength`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgPathElementGetPathSegmentAtLength {
    _detected: (),
}

impl SvgPathElementGetPathSegmentAtLength {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGPathElement.getPathSegmentAtLength")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
