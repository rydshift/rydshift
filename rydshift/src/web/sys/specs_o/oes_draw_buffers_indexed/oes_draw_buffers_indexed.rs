// What `OES_draw_buffers_indexed` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OES_draw_buffers_indexed`: [MDN](https://developer.mozilla.org/docs/Web/API/OES_draw_buffers_indexed).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OES_draw_buffers_indexed"))]
pub struct OesDrawBuffersIndexed {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OesDrawBuffersIndexed {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OesDrawBuffersIndexed {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OesDrawBuffersIndexed {}

impl Handle for OesDrawBuffersIndexed {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl OesDrawBuffersIndexed {
    /// `OES_draw_buffers_indexed.enableiOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enableiOES"))]
    pub fn enablei_oes(&self, target: u32, index: u32) {
        let _ = (target, index);
        match self.absent {}
    }

    /// `OES_draw_buffers_indexed.disableiOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disableiOES"))]
    pub fn disablei_oes(&self, target: u32, index: u32) {
        let _ = (target, index);
        match self.absent {}
    }

    /// `OES_draw_buffers_indexed.blendEquationiOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendEquationiOES"))]
    pub fn blend_equationi_oes(&self, buf: u32, mode: u32) {
        let _ = (buf, mode);
        match self.absent {}
    }

    /// `OES_draw_buffers_indexed.blendEquationSeparateiOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendEquationSeparateiOES"))]
    pub fn blend_equation_separatei_oes(&self, buf: u32, mode_rgb: u32, mode_alpha: u32) {
        let _ = (buf, mode_rgb, mode_alpha);
        match self.absent {}
    }

    /// `OES_draw_buffers_indexed.blendFunciOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendFunciOES"))]
    pub fn blend_funci_oes(&self, buf: u32, src: u32, dst: u32) {
        let _ = (buf, src, dst);
        match self.absent {}
    }

    /// `OES_draw_buffers_indexed.blendFuncSeparateiOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendFuncSeparateiOES"))]
    pub fn blend_func_separatei_oes(
        &self,
        buf: u32,
        src_rgb: u32,
        dst_rgb: u32,
        src_alpha: u32,
        dst_alpha: u32,
    ) {
        let _ = (buf, src_rgb, dst_rgb, src_alpha, dst_alpha);
        match self.absent {}
    }

    /// `OES_draw_buffers_indexed.colorMaskiOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "colorMaskiOES"))]
    pub fn color_maski_oes(&self, buf: u32, r: bool, g: bool, b: bool, a: bool) {
        let _ = (buf, r, g, b, a);
        match self.absent {}
    }
}
