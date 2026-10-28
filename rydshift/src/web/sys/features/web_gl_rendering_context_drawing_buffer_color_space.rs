// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WebGLRenderingContext.drawingBufferColorSpace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferColorSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGlRenderingContextDrawingBufferColorSpace {
    _detected: (),
}

impl WebGlRenderingContextDrawingBufferColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGLRenderingContext.drawingBufferColorSpace")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.unpackColorSpace`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGLRenderingContext.unpackColorSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGlRenderingContextUnpackColorSpace {
    _detected: (),
}

impl WebGlRenderingContextUnpackColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGLRenderingContext.unpackColorSpace")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.drawingBufferStorage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferStorage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGlRenderingContextDrawingBufferStorage {
    _detected: (),
}

impl WebGlRenderingContextDrawingBufferStorage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGLRenderingContext.drawingBufferStorage")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.makeXRCompatible`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.makeXRCompatible`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGlRenderingContextMakeXrCompatible {
    _detected: (),
}

impl WebGlRenderingContextMakeXrCompatible {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGLRenderingContext.makeXRCompatible")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.texImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texImage2D`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGlRenderingContextTexImage2D {
    _detected: (),
}

impl WebGlRenderingContextTexImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGLRenderingContext.texImage2D")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.texSubImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texSubImage2D`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGlRenderingContextTexSubImage2D {
    _detected: (),
}

impl WebGlRenderingContextTexSubImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGLRenderingContext.texSubImage2D")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferFormat`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextDrawingBufferFormat {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGL2RenderingContext.drawingBufferFormat")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferColorSpace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferColorSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextDrawingBufferColorSpace {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGL2RenderingContext.drawingBufferColorSpace")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.unpackColorSpace`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGL2RenderingContext.unpackColorSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextUnpackColorSpace {
    _detected: (),
}

impl WebGl2RenderingContextUnpackColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGL2RenderingContext.unpackColorSpace")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferStorage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferStorage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextDrawingBufferStorage {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferStorage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebGL2RenderingContext.drawingBufferStorage")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
