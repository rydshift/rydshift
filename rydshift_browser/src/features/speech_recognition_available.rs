//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, SpeechRecognition, Window, WorkerGlobalScope};

/// Proof that the scope has `SpeechRecognition.available`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.available_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechRecognitionAvailable {
    _detected: (),
}

impl SpeechRecognitionAvailable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "SpeechRecognition.available")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognition.install`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.install_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechRecognitionInstall {
    _detected: (),
}

impl SpeechRecognitionInstall {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "SpeechRecognition.install"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionErrorEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionErrorEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechRecognitionErrorEvent {
    _detected: (),
}

impl SpeechRecognitionErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "SpeechRecognitionErrorEvent")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionAlternative`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionAlternative`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechRecognitionAlternative {
    _detected: (),
}

impl SpeechRecognitionAlternative {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "SpeechRecognitionAlternative")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionResult`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechRecognitionResult {
    _detected: (),
}

impl SpeechRecognitionResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SpeechRecognitionResult"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionResultList`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResultList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechRecognitionResultList {
    _detected: (),
}

impl SpeechRecognitionResultList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "SpeechRecognitionResultList")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechRecognitionEvent {
    _detected: (),
}

impl SpeechRecognitionEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SpeechRecognitionEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechGrammarList`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechGrammarList {
    _detected: (),
}

impl SpeechGrammarList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SpeechGrammarList"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionPhrase`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SpeechRecognitionPhrase {
    _detected: (),
}

impl SpeechRecognitionPhrase {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SpeechRecognitionPhrase"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContentIndex`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndex`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ContentIndex {
    _detected: (),
}

impl ContentIndex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ContentIndex"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContentIndexEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContentIndexEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ContentIndexEvent {
    _detected: (),
}

impl ContentIndexEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ContentIndexEvent"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_texture_compression_rgtc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_texture_compression_rgtc`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ExtTextureCompressionRgtc {
    _detected: (),
}

impl ExtTextureCompressionRgtc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "EXT_texture_compression_rgtc")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RemotePlayback`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RemotePlayback {
    _detected: (),
}

impl RemotePlayback {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RemotePlayback"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Highlight`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Highlight {
    _detected: (),
}

impl Highlight {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Highlight"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HighlightRegistry`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HighlightRegistry {
    _detected: (),
}

impl HighlightRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HighlightRegistry"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HighlightRegistry.highlightsFromPoint`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HighlightRegistry.highlightsFromPoint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HighlightRegistryHighlightsFromPoint {
    _detected: (),
}

impl HighlightRegistryHighlightsFromPoint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HighlightRegistry.highlightsFromPoint")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Touch`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Touch`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    _detected: (),
}

impl Touch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Touch"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
