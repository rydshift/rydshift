// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `IdentityCredential.isAutoSelected`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredential.isAutoSelected`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdentityCredentialIsAutoSelected {
    _detected: (),
}

impl IdentityCredentialIsAutoSelected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "IdentityCredential.isAutoSelected")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IdentityCredential.configURL`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredential.configURL`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdentityCredentialConfigUrl {
    _detected: (),
}

impl IdentityCredentialConfigUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "IdentityCredential.configURL")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IdentityCredentialError`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredentialError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdentityCredentialError {
    _detected: (),
}

impl IdentityCredentialError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "IdentityCredentialError"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IdentityCredentialError.error`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityCredentialError.error`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdentityCredentialErrorError {
    _detected: (),
}

impl IdentityCredentialErrorError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "IdentityCredentialError.error")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IdentityProvider`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityProvider`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdentityProvider {
    _detected: (),
}

impl IdentityProvider {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "IdentityProvider"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IdentityProvider.close`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityProvider.close_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdentityProviderClose {
    _detected: (),
}

impl IdentityProviderClose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "IdentityProvider.close"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IdentityProvider.resolve`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdentityProvider.resolve_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdentityProviderResolve {
    _detected: (),
}

impl IdentityProviderResolve {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "IdentityProvider.resolve"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Translator`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Translator`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Translator {
    _detected: (),
}

impl Translator {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Translator"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LanguageDetector`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LanguageDetector {
    _detected: (),
}

impl LanguageDetector {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LanguageDetector"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognition`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognition {
    _detected: (),
}

impl SpeechRecognition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SpeechRecognition"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognition.continuous`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.continuous`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionContinuous {
    _detected: (),
}

impl SpeechRecognitionContinuous {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SpeechRecognition.continuous")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SpeechRecognition.unspokenPunctuation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.unspokenPunctuation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SpeechRecognitionUnspokenPunctuation {
    _detected: (),
}

impl SpeechRecognitionUnspokenPunctuation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SpeechRecognition.unspokenPunctuation")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
