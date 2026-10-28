// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.renderbufferStorageMultisample`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "renderbufferStorageMultisample")
    )]
    pub fn renderbuffer_storage_multisample(
        &self,
        target: u32,
        samples: i32,
        internalformat: u32,
        width: i32,
        height: i32,
    ) {
        let _ = (target, samples, internalformat, width, height);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texStorage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texStorage2D"))]
    pub fn tex_storage_2_d(
        &self,
        target: u32,
        levels: i32,
        internalformat: u32,
        width: i32,
        height: i32,
    ) {
        let _ = (target, levels, internalformat, width, height);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texStorage3D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texStorage3D"))]
    pub fn tex_storage_3_d(
        &self,
        target: u32,
        levels: i32,
        internalformat: u32,
        width: i32,
        height: i32,
        depth: i32,
    ) {
        let _ = (target, levels, internalformat, width, height, depth);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage3D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage3D", throws))]
    pub fn tex_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_g_lintptr(
        &self,
        arguments: WebGl2RenderingContextTexImage3DPboOffsetArguments,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage3D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage3D", throws))]
    pub fn tex_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        arguments: WebGl2RenderingContextTexImage3DSourceArguments,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage3D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage3D", throws))]
    pub fn tex_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        arguments: WebGl2RenderingContextTexImage3DSrcDataArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texImage3D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage3D", throws))]
    pub fn tex_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view_and_unsigned_long_long(
        &self,
        arguments: WebGl2RenderingContextTexImage3DSrcDataSrcOffsetArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texSubImage3D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage3D", throws))]
    pub fn tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_g_lintptr(
        &self,
        arguments: WebGl2RenderingContextTexSubImage3DPboOffsetArguments,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texSubImage3D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage3D", throws))]
    pub fn tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        arguments: WebGl2RenderingContextTexSubImage3DSourceArguments,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texSubImage3D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage3D", throws))]
    pub fn tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        arguments: WebGl2RenderingContextTexSubImage3DSrcDataArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }
}
