// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexSubImage2D,
        arguments: WebGl2RenderingContextTexSubImage2DWidthHeightSourceArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view_and_unsigned_long_long(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextTexSubImage2D,
        arguments: WebGl2RenderingContextTexSubImage2DWidthHeightSrcDataSrcOffsetArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.compressedTexImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexImage2D"))]
    pub fn compressed_tex_image_2_d_with_g_lenum_and_g_lint_and_g_lenum_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lsizei_and_g_lintptr(
        &self,
        arguments: WebGl2RenderingContextCompressedTexImage2DImageSizeOffsetArguments,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.compressedTexImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexImage2D"))]
    pub fn compressed_tex_image_2_d_with_g_lenum_and_g_lint_and_g_lenum_and_g_lsizei_and_g_lsizei_and_g_lint_and_array_buffer_view(
        &self,
        arguments: WebGl2RenderingContextCompressedTexImage2DSrcDataArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.compressedTexImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexImage2D"))]
    pub fn compressed_tex_image_2_d_with_g_lenum_and_g_lint_and_g_lenum_and_g_lsizei_and_g_lsizei_and_g_lint_and_array_buffer_view_and_unsigned_long_long(
        &self,
        arguments: WebGl2RenderingContextCompressedTexImage2DSrcDataSrcOffsetArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.compressedTexImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexImage2D"))]
    pub fn compressed_tex_image_2_d_with_g_lenum_and_g_lint_and_g_lenum_and_g_lsizei_and_g_lsizei_and_g_lint_and_array_buffer_view_and_unsigned_long_long_and_g_luint(
        &self,
        arguments: WebGl2RenderingContextCompressedTexImage2DSrcDataSrcOffsetSrcLengthOverrideArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.compressedTexSubImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexSubImage2D"))]
    pub fn compressed_tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lsizei_and_g_lintptr(
        &self,
        arguments: WebGl2RenderingContextCompressedTexSubImage2DImageSizeOffsetArguments,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.compressedTexSubImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexSubImage2D"))]
    pub fn compressed_tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view(
        &self,
        arguments: WebGl2RenderingContextCompressedTexSubImage2DSrcDataArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.compressedTexSubImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexSubImage2D"))]
    pub fn compressed_tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view_and_unsigned_long_long(
        &self,
        arguments: WebGl2RenderingContextCompressedTexSubImage2DSrcDataSrcOffsetArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.compressedTexSubImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexSubImage2D"))]
    pub fn compressed_tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view_and_unsigned_long_long_and_g_luint(
        &self,
        arguments: WebGl2RenderingContextCompressedTexSubImage2DSrcDataSrcOffsetSrcLengthOverrideArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }
}
