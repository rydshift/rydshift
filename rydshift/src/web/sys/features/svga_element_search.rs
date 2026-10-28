// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `SVGAElement.search`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.search`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementSearch {
    _detected: (),
}

impl SvgaElementSearch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.search"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.hash`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.hash`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementHash {
    _detected: (),
}

impl SvgaElementHash {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.hash"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.hreflang`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.hreflang`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementHreflang {
    _detected: (),
}

impl SvgaElementHreflang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.hreflang"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.type`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.type`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementType {
    _detected: (),
}

impl SvgaElementType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.type"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_pvrtc`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_pvrtc`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglCompressedTexturePvrtc {
    _detected: (),
}

impl WebglCompressedTexturePvrtc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "WEBGL_compressed_texture_pvrtc")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_s3tc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_s3tc`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglCompressedTextureS3Tc {
    _detected: (),
}

impl WebglCompressedTextureS3Tc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "WEBGL_compressed_texture_s3tc")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_s3tc_srgb`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_s3tc_srgb`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglCompressedTextureS3TcSrgb {
    _detected: (),
}

impl WebglCompressedTextureS3TcSrgb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "WEBGL_compressed_texture_s3tc_srgb")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_draw_buffers`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_draw_buffers`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglDrawBuffers {
    _detected: (),
}

impl WebglDrawBuffers {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "WEBGL_draw_buffers"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_multi_draw`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_multi_draw`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglMultiDraw {
    _detected: (),
}

impl WebglMultiDraw {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "WEBGL_multi_draw"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Accelerometer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Accelerometer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Accelerometer {
    _detected: (),
}

impl Accelerometer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Accelerometer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LinearAccelerationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LinearAccelerationSensor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LinearAccelerationSensor {
    _detected: (),
}

impl LinearAccelerationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "LinearAccelerationSensor")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
