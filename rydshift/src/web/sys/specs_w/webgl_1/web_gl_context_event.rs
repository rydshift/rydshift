// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLContextEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLContextEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLContextEvent"))]
pub struct WebGlContextEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for WebGlContextEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for WebGlContextEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlContextEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlContextEvent {}

impl Handle for WebGlContextEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlContextEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLContextEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebGlContextEvent {
    /// `new WebGLContextEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "WebGLContextEvent", throws)
    )]
    pub fn new(scope: &Global, type_: &str) -> Result<WebGlContextEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new WebGLContextEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "WebGLContextEvent", throws)
    )]
    pub fn new_with_event_init(
        scope: &Global,
        type_: &str,
        event_init: &WebGlContextEventInit,
    ) -> Result<WebGlContextEvent, JsError> {
        let _ = (type_, event_init);
        match scope.absent {}
    }

    /// `WebGLContextEvent.statusMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "statusMessage"))]
    pub fn status_message(&self) -> String {
        match self.absent {}
    }
}

/// The arguments of `WebGl2RenderingContext::copy_tex_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCopyTexImage2DArguments {
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub border: i32,
}

/// The arguments of `WebGl2RenderingContext::copy_tex_sub_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCopyTexSubImage2DArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.canvas`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canvas"))]
    pub fn canvas(&self) -> HtmlCanvasElementOrOffscreenCanvas {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "drawingBufferWidth"))]
    pub fn drawing_buffer_width(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "drawingBufferHeight"))]
    pub fn drawing_buffer_height(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferFormat`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "drawingBufferFormat"))]
    pub fn drawing_buffer_format(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextDrawingBufferFormat,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferColorSpace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "drawingBufferColorSpace"))]
    pub fn drawing_buffer_color_space(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextDrawingBufferColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferColorSpace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "drawingBufferColorSpace"))]
    pub fn set_drawing_buffer_color_space(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextDrawingBufferColorSpace,
        value: PredefinedColorSpace,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.unpackColorSpace`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGL2RenderingContext.unpackColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "unpackColorSpace"))]
    pub fn unpack_color_space(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextUnpackColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.unpackColorSpace`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGL2RenderingContext.unpackColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "unpackColorSpace"))]
    pub fn set_unpack_color_space(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextUnpackColorSpace,
        value: PredefinedColorSpace,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getContextAttributes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContextAttributes"))]
    pub fn get_context_attributes(&self) -> Option<WebGlContextAttributes> {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isContextLost`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isContextLost"))]
    pub fn is_context_lost(&self) -> bool {
        match self.absent {}
    }
}
