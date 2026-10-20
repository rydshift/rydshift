// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.vertexAttrib4f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttrib4f"))]
    pub fn vertex_attrib_4_f(&self, index: u32, x: f32, y: f32, z: f32, w: f32) {
        let _ = (index, x, y, z, w);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib1fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttrib1fv"))]
    pub fn vertex_attrib_1_fv(&self, index: u32, values: Float32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttrib2fv"))]
    pub fn vertex_attrib_2_fv(&self, index: u32, values: Float32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttrib3fv"))]
    pub fn vertex_attrib_3_fv(&self, index: u32, values: Float32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttrib4fv"))]
    pub fn vertex_attrib_4_fv(&self, index: u32, values: Float32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttribPointer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttribPointer"))]
    pub fn vertex_attrib_pointer(
        &self,
        index: u32,
        size: i32,
        type_: u32,
        normalized: bool,
        stride: i32,
        offset: i64,
    ) {
        let _ = (index, size, type_, normalized, stride, offset);
        match self.absent {}
    }

    /// `WebGLRenderingContext.viewport`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "viewport"))]
    pub fn viewport(&self, x: i32, y: i32, width: i32, height: i32) {
        let _ = (x, y, width, height);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bufferData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "bufferData"))]
    pub fn buffer_data_with_g_lenum_and_g_lsizeiptr_and_g_lenum(
        &self,
        target: u32,
        size: i64,
        usage: u32,
    ) {
        let _ = (target, size, usage);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bufferData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "bufferData"))]
    pub fn buffer_data_with_g_lenum_and_allow_shared_buffer_source_and_g_lenum(
        &self,
        target: u32,
        data: Option<&[u8]>,
        usage: u32,
    ) {
        let _ = (target, data, usage);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "bufferSubData"))]
    pub fn buffer_sub_data(&self, target: u32, offset: i64, data: &[u8]) {
        let _ = (target, offset, data);
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.compressedTexImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "compressedTexImage2D"))]
    pub fn compressed_tex_image_2_d(
        &self,
        arguments: WebGlRenderingContextCompressedTexImage2DArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.compressedTexSubImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "compressedTexSubImage2D"))]
    pub fn compressed_tex_sub_image_2_d(
        &self,
        arguments: WebGlRenderingContextCompressedTexSubImage2DArguments<'_>,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.readPixels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readPixels", throws))]
    pub fn read_pixels(
        &self,
        arguments: WebGlRenderingContextReadPixelsArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift::host(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        feature: crate::features::WebGlRenderingContextTexImage2D,
        arguments: WebGlRenderingContextTexImage2DWidthHeightBorderPixelsArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGLRenderingContext.texImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texImage2D`).
    #[cfg_attr(rydshift, rydshift::host(method = "texImage2D", throws))]
    pub fn tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        feature: crate::features::WebGlRenderingContextTexImage2D,
        arguments: WebGlRenderingContextTexImage2DSourceArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGLRenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift::host(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        feature: crate::features::WebGlRenderingContextTexSubImage2D,
        arguments: WebGlRenderingContextTexSubImage2DWidthHeightPixelsArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGLRenderingContext.texSubImage2D`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texSubImage2D`).
    #[cfg_attr(rydshift, rydshift::host(method = "texSubImage2D", throws))]
    pub fn tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source(
        &self,
        feature: crate::features::WebGlRenderingContextTexSubImage2D,
        arguments: WebGlRenderingContextTexSubImage2DSourceArguments,
    ) -> Result<(), JsError> {
        let _ = (feature, arguments);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform1fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform1fv"))]
    pub fn uniform_1_fv(&self, location: Option<&WebGlUniformLocation>, v: Float32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform2fv"))]
    pub fn uniform_2_fv(&self, location: Option<&WebGlUniformLocation>, v: Float32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform3fv"))]
    pub fn uniform_3_fv(&self, location: Option<&WebGlUniformLocation>, v: Float32List) {
        let _ = (location, v);
        match self.absent {}
    }
}
