// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.bufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferSubData"))]
    pub fn buffer_sub_data_with_g_lenum_and_g_lintptr_and_array_buffer_view_and_unsigned_long_long(
        &self,
        target: u32,
        dst_byte_offset: i64,
        src_data: &[u8],
        src_offset: u64,
    ) {
        let _ = (target, dst_byte_offset, src_data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferSubData"))]
    pub fn buffer_sub_data_with_g_lenum_and_g_lintptr_and_array_buffer_view_and_unsigned_long_long_and_g_luint(
        &self,
        target: u32,
        dst_byte_offset: i64,
        src_data: &[u8],
        src_offset: u64,
        length: u32,
    ) {
        let _ = (target, dst_byte_offset, src_data, src_offset, length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexImage2D,
        arguments: WebGl2RenderingContextTexImage2DWidthHeightBorderPixelsArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexImage2D,
        arguments: WebGl2RenderingContextTexImage2DSourceArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexSubImage2D,
        arguments: WebGl2RenderingContextTexSubImage2DWidthHeightPixelsArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexSubImage2D,
        arguments: WebGl2RenderingContextTexSubImage2DSourceArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_g_lintptr(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexImage2D,
        arguments: WebGl2RenderingContextTexImage2DWidthHeightBorderPboOffsetArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexImage2D,
        arguments: WebGl2RenderingContextTexImage2DWidthHeightBorderSourceArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view_and_unsigned_long_long(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexImage2D,
        arguments: WebGl2RenderingContextTexImage2DWidthHeightBorderSrcDataSrcOffsetArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_g_lintptr(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexSubImage2D,
        arguments: WebGl2RenderingContextTexSubImage2DWidthHeightPboOffsetArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }
}
