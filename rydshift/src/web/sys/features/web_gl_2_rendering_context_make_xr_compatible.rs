// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WebGL2RenderingContext.makeXRCompatible`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.makeXRCompatible`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextMakeXrCompatible {
    _detected: (),
}

impl WebGl2RenderingContextMakeXrCompatible {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGL2RenderingContext.makeXRCompatible")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.texImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texImage2D`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextTexImage2D {
    _detected: (),
}

impl WebGl2RenderingContextTexImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGL2RenderingContext.texImage2D")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.texSubImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texSubImage2D`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextTexSubImage2D {
    _detected: (),
}

impl WebGl2RenderingContextTexSubImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGL2RenderingContext.texSubImage2D")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimits {
    _detected: (),
}

impl GpuSupportedLimits {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUSupportedLimits"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxImmediateSize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxImmediateSize`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxImmediateSize {
    _detected: (),
}

impl GpuSupportedLimitsMaxImmediateSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPUSupportedLimits.maxImmediateSize")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageBuffersInVertexStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersInVertexStage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxStorageBuffersInVertexStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageBuffersInVertexStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPUSupportedLimits.maxStorageBuffersInVertexStage")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageBuffersInFragmentStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersInFragmentStage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxStorageBuffersInFragmentStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageBuffersInFragmentStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPUSupportedLimits.maxStorageBuffersInFragmentStage")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageTexturesInVertexStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesInVertexStage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxStorageTexturesInVertexStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageTexturesInVertexStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPUSupportedLimits.maxStorageTexturesInVertexStage")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageTexturesInFragmentStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesInFragmentStage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxStorageTexturesInFragmentStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageTexturesInFragmentStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPUSupportedLimits.maxStorageTexturesInFragmentStage")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedFeatures`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedFeatures`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedFeatures {
    _detected: (),
}

impl GpuSupportedFeatures {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUSupportedFeatures"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
