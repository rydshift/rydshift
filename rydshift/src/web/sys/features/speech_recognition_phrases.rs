// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `SpeechRecognition.phrases`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.phrases`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionPhrases {
    _detected: (),
}

impl SpeechRecognitionPhrases {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "SpeechRecognition.phrases")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognition.available`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.available_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionAvailable {
    _detected: (),
}

impl SpeechRecognitionAvailable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_static = "SpeechRecognition.available")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognition.install`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.install_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionInstall {
    _detected: (),
}

impl SpeechRecognitionInstall {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_static = "SpeechRecognition.install")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionErrorEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionErrorEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionErrorEvent {
    _detected: (),
}

impl SpeechRecognitionErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "SpeechRecognitionErrorEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionAlternative`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionAlternative`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionAlternative {
    _detected: (),
}

impl SpeechRecognitionAlternative {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "SpeechRecognitionAlternative")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionResult`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResult`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionResult {
    _detected: (),
}

impl SpeechRecognitionResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "SpeechRecognitionResult")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionResultList`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResultList`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionResultList {
    _detected: (),
}

impl SpeechRecognitionResultList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "SpeechRecognitionResultList")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionEvent {
    _detected: (),
}

impl SpeechRecognitionEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "SpeechRecognitionEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechGrammarList`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechGrammarList {
    _detected: (),
}

impl SpeechGrammarList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "SpeechGrammarList"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognitionPhrase`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionPhrase {
    _detected: (),
}

impl SpeechRecognitionPhrase {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "SpeechRecognitionPhrase")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechSynthesisUtterance.onboundary`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SpeechSynthesisUtterance.boundary_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechSynthesisUtteranceOnboundary {
    _detected: (),
}

impl SpeechSynthesisUtteranceOnboundary {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "SpeechSynthesisUtterance.onboundary")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
