// What `WEBGL_multi_draw` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_multi_draw`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_multi_draw).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_multi_draw`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WEBGL_multi_draw"))]
pub struct WebglMultiDraw {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglMultiDraw {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglMultiDraw {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglMultiDraw {}

impl Handle for WebglMultiDraw {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

/// The arguments of `WebglMultiDraw::multi_draw_elements_webgl`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebglMultiDrawMultiDrawElementsWebglArguments {
    pub mode: u32,
    pub counts_list: Int32ArrayOrGLsizeiSequence,
    pub counts_offset: u64,
    pub type_: u32,
    pub offsets_list: Int32ArrayOrGLsizeiSequence,
    pub offsets_offset: u64,
    pub drawcount: i32,
}

/// The arguments of `WebglMultiDraw::multi_draw_arrays_instanced_webgl`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebglMultiDrawMultiDrawArraysInstancedWebglArguments {
    pub mode: u32,
    pub firsts_list: Int32ArrayOrGLintSequence,
    pub firsts_offset: u64,
    pub counts_list: Int32ArrayOrGLsizeiSequence,
    pub counts_offset: u64,
    pub instance_counts_list: Int32ArrayOrGLsizeiSequence,
    pub instance_counts_offset: u64,
    pub drawcount: i32,
}

/// The arguments of `WebglMultiDraw::multi_draw_elements_instanced_webgl`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebglMultiDrawMultiDrawElementsInstancedWebglArguments {
    pub mode: u32,
    pub counts_list: Int32ArrayOrGLsizeiSequence,
    pub counts_offset: u64,
    pub type_: u32,
    pub offsets_list: Int32ArrayOrGLsizeiSequence,
    pub offsets_offset: u64,
    pub instance_counts_list: Int32ArrayOrGLsizeiSequence,
    pub instance_counts_offset: u64,
    pub drawcount: i32,
}

impl WebglMultiDraw {
    /// `WEBGL_multi_draw.multiDrawArraysWEBGL`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_multi_draw.multiDrawArraysWEBGL`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "multiDrawArraysWEBGL"))]
    pub fn multi_draw_arrays_webgl(
        &self,
        mode: u32,
        firsts_list: Int32ArrayOrGLintSequence,
        firsts_offset: u64,
        counts_list: Int32ArrayOrGLsizeiSequence,
        counts_offset: u64,
        drawcount: i32,
    ) {
        let _ = (
            mode,
            firsts_list,
            firsts_offset,
            counts_list,
            counts_offset,
            drawcount,
        );
        match self.absent {}
    }

    /// `WEBGL_multi_draw.multiDrawElementsWEBGL`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_multi_draw.multiDrawElementsWEBGL`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "multiDrawElementsWEBGL"))]
    pub fn multi_draw_elements_webgl(
        &self,
        arguments: WebglMultiDrawMultiDrawElementsWebglArguments,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WEBGL_multi_draw.multiDrawArraysInstancedWEBGL`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_multi_draw.multiDrawArraysInstancedWEBGL`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "multiDrawArraysInstancedWEBGL"))]
    pub fn multi_draw_arrays_instanced_webgl(
        &self,
        arguments: WebglMultiDrawMultiDrawArraysInstancedWebglArguments,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WEBGL_multi_draw.multiDrawElementsInstancedWEBGL`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_multi_draw.multiDrawElementsInstancedWEBGL`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "multiDrawElementsInstancedWEBGL")
    )]
    pub fn multi_draw_elements_instanced_webgl(
        &self,
        arguments: WebglMultiDrawMultiDrawElementsInstancedWebglArguments,
    ) {
        let _ = arguments;
        match self.absent {}
    }
}
