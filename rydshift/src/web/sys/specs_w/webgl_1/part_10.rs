// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.compressedTexImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexImage2D"))]
    pub fn compressed_tex_image_2_d(
        &self,
        arguments: WebGlRenderingContextCompressedTexImage2DArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.compressedTexSubImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compressedTexSubImage2D"))]
    pub fn compressed_tex_sub_image_2_d(
        &self,
        arguments: WebGlRenderingContextCompressedTexSubImage2DArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.readPixels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "readPixels", throws))]
    pub fn read_pixels(
        &self,
        arguments: WebGlRenderingContextReadPixelsArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextTexImage2D,
        arguments: WebGlRenderingContextTexImage2DWidthHeightBorderPixelsArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGLRenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextTexImage2D,
        arguments: WebGlRenderingContextTexImage2DSourceArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGLRenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextTexSubImage2D,
        arguments: WebGlRenderingContextTexSubImage2DWidthHeightPixelsArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGLRenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextTexSubImage2D,
        arguments: WebGlRenderingContextTexSubImage2DSourceArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform1fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1fv"))]
    pub fn uniform_1_fv(&self, location: Option<&WebGlUniformLocation>, v: Float32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2fv"))]
    pub fn uniform_2_fv(&self, location: Option<&WebGlUniformLocation>, v: Float32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3fv"))]
    pub fn uniform_3_fv(&self, location: Option<&WebGlUniformLocation>, v: Float32List) {
        let _ = (location, v);
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.uniform4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4fv"))]
    pub fn uniform_4_fv(&self, location: Option<&WebGlUniformLocation>, v: Float32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform1iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1iv"))]
    pub fn uniform_1_iv(&self, location: Option<&WebGlUniformLocation>, v: Int32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform2iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2iv"))]
    pub fn uniform_2_iv(&self, location: Option<&WebGlUniformLocation>, v: Int32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform3iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3iv"))]
    pub fn uniform_3_iv(&self, location: Option<&WebGlUniformLocation>, v: Int32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform4iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4iv"))]
    pub fn uniform_4_iv(&self, location: Option<&WebGlUniformLocation>, v: Int32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniformMatrix2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2fv"))]
    pub fn uniform_matrix_2_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        value: Float32List,
    ) {
        let _ = (location, transpose, value);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniformMatrix3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3fv"))]
    pub fn uniform_matrix_3_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        value: Float32List,
    ) {
        let _ = (location, transpose, value);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniformMatrix4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4fv"))]
    pub fn uniform_matrix_4_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        value: Float32List,
    ) {
        let _ = (location, transpose, value);
        match self.absent {}
    }
}
