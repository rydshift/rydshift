// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ImageDecoder`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageDecoder {
    _detected: (),
}

impl ImageDecoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ImageDecoder"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageTrackList`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrackList`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageTrackList {
    _detected: (),
}

impl ImageTrackList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ImageTrackList"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageTrack`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrack`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageTrack {
    _detected: (),
}

impl ImageTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ImageTrack"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SubtleCrypto.encapsulateKey`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.encapsulateKey`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SubtleCryptoEncapsulateKey {
    _detected: (),
}

impl SubtleCryptoEncapsulateKey {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "SubtleCrypto.encapsulateKey")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SubtleCrypto.encapsulateBits`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.encapsulateBits`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SubtleCryptoEncapsulateBits {
    _detected: (),
}

impl SubtleCryptoEncapsulateBits {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "SubtleCrypto.encapsulateBits")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SubtleCrypto.decapsulateKey`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.decapsulateKey`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SubtleCryptoDecapsulateKey {
    _detected: (),
}

impl SubtleCryptoDecapsulateKey {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "SubtleCrypto.decapsulateKey")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SubtleCrypto.decapsulateBits`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.decapsulateBits`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SubtleCryptoDecapsulateBits {
    _detected: (),
}

impl SubtleCryptoDecapsulateBits {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "SubtleCrypto.decapsulateBits")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SubtleCrypto.getPublicKey`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.getPublicKey`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SubtleCryptoGetPublicKey {
    _detected: (),
}

impl SubtleCryptoGetPublicKey {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "SubtleCrypto.getPublicKey")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SubtleCrypto.supports`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SubtleCrypto.supports_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SubtleCryptoSupports {
    _detected: (),
}

impl SubtleCryptoSupports {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_static = "SubtleCrypto.supports"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLObject`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLObject`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGlObject {
    _detected: (),
}

impl WebGlObject {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "WebGLObject"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.drawingBufferFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferFormat`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGlRenderingContextDrawingBufferFormat {
    _detected: (),
}

impl WebGlRenderingContextDrawingBufferFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGLRenderingContext.drawingBufferFormat")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
