// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.copyBufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyBufferSubData"))]
    pub fn copy_buffer_sub_data(
        &self,
        read_target: u32,
        write_target: u32,
        read_offset: i64,
        write_offset: i64,
        size: i64,
    ) {
        let _ = (read_target, write_target, read_offset, write_offset, size);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getBufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getBufferSubData"))]
    pub fn get_buffer_sub_data(&self, target: u32, src_byte_offset: i64, dst_buffer: &[u8]) {
        let _ = (target, src_byte_offset, dst_buffer);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getBufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getBufferSubData"))]
    pub fn get_buffer_sub_data_with_dst_offset(
        &self,
        target: u32,
        src_byte_offset: i64,
        dst_buffer: &[u8],
        dst_offset: u64,
    ) {
        let _ = (target, src_byte_offset, dst_buffer, dst_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getBufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getBufferSubData"))]
    pub fn get_buffer_sub_data_with_dst_offset_and_length(
        &self,
        target: u32,
        src_byte_offset: i64,
        dst_buffer: &[u8],
        dst_offset: u64,
        length: u32,
    ) {
        let _ = (target, src_byte_offset, dst_buffer, dst_offset, length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.blitFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blitFramebuffer"))]
    pub fn blit_framebuffer(&self, arguments: WebGl2RenderingContextBlitFramebufferArguments) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.framebufferTextureLayer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "framebufferTextureLayer"))]
    pub fn framebuffer_texture_layer(
        &self,
        target: u32,
        attachment: u32,
        texture: Option<&WebGlTexture>,
        level: i32,
        layer: i32,
    ) {
        let _ = (target, attachment, texture, level, layer);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.invalidateFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "invalidateFramebuffer", throws))]
    pub fn invalidate_framebuffer(&self, target: u32, attachments: &[u32]) -> Result<(), JsError> {
        let _ = (target, attachments);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.invalidateSubFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "invalidateSubFramebuffer", throws)
    )]
    pub fn invalidate_sub_framebuffer(
        &self,
        target: u32,
        attachments: &[u32],
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> Result<(), JsError> {
        let _ = (target, attachments, x, y, width, height);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.readBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "readBuffer"))]
    pub fn read_buffer(&self, src: u32) {
        let _ = src;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getInternalformatParameter`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getInternalformatParameter", throws)
    )]
    pub fn get_internalformat_parameter(
        &self,
        target: u32,
        internalformat: u32,
        pname: u32,
    ) -> Result<JsValue, JsError> {
        let _ = (target, internalformat, pname);
        match self.absent {}
    }
}
