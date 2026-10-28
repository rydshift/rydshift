// What `WEBGL_draw_buffers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_draw_buffers`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_draw_buffers).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_draw_buffers`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WEBGL_draw_buffers"))]
pub struct WebglDrawBuffers {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglDrawBuffers {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglDrawBuffers {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglDrawBuffers {}

impl Handle for WebglDrawBuffers {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglDrawBuffers {
    /// `WEBGL_draw_buffers.drawBuffersWEBGL`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_draw_buffers.drawBuffersWEBGL`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawBuffersWEBGL"))]
    pub fn draw_buffers_webgl(&self, buffers: &[u32]) {
        let _ = buffers;
        match self.absent {}
    }
}

impl WebglDrawBuffers {
    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT0_WEBGL`.
    pub const COLOR_ATTACHMENT0_WEBGL: u32 = 0x8CE0;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT1_WEBGL`.
    pub const COLOR_ATTACHMENT1_WEBGL: u32 = 0x8CE1;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT2_WEBGL`.
    pub const COLOR_ATTACHMENT2_WEBGL: u32 = 0x8CE2;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT3_WEBGL`.
    pub const COLOR_ATTACHMENT3_WEBGL: u32 = 0x8CE3;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT4_WEBGL`.
    pub const COLOR_ATTACHMENT4_WEBGL: u32 = 0x8CE4;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT5_WEBGL`.
    pub const COLOR_ATTACHMENT5_WEBGL: u32 = 0x8CE5;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT6_WEBGL`.
    pub const COLOR_ATTACHMENT6_WEBGL: u32 = 0x8CE6;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT7_WEBGL`.
    pub const COLOR_ATTACHMENT7_WEBGL: u32 = 0x8CE7;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT8_WEBGL`.
    pub const COLOR_ATTACHMENT8_WEBGL: u32 = 0x8CE8;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT9_WEBGL`.
    pub const COLOR_ATTACHMENT9_WEBGL: u32 = 0x8CE9;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT10_WEBGL`.
    pub const COLOR_ATTACHMENT10_WEBGL: u32 = 0x8CEA;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT11_WEBGL`.
    pub const COLOR_ATTACHMENT11_WEBGL: u32 = 0x8CEB;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT12_WEBGL`.
    pub const COLOR_ATTACHMENT12_WEBGL: u32 = 0x8CEC;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT13_WEBGL`.
    pub const COLOR_ATTACHMENT13_WEBGL: u32 = 0x8CED;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT14_WEBGL`.
    pub const COLOR_ATTACHMENT14_WEBGL: u32 = 0x8CEE;

    /// `WEBGL_draw_buffers.COLOR_ATTACHMENT15_WEBGL`.
    pub const COLOR_ATTACHMENT15_WEBGL: u32 = 0x8CEF;

    /// `WEBGL_draw_buffers.DRAW_BUFFER0_WEBGL`.
    pub const DRAW_BUFFER0_WEBGL: u32 = 0x8825;

    /// `WEBGL_draw_buffers.DRAW_BUFFER1_WEBGL`.
    pub const DRAW_BUFFER1_WEBGL: u32 = 0x8826;

    /// `WEBGL_draw_buffers.DRAW_BUFFER2_WEBGL`.
    pub const DRAW_BUFFER2_WEBGL: u32 = 0x8827;

    /// `WEBGL_draw_buffers.DRAW_BUFFER3_WEBGL`.
    pub const DRAW_BUFFER3_WEBGL: u32 = 0x8828;

    /// `WEBGL_draw_buffers.DRAW_BUFFER4_WEBGL`.
    pub const DRAW_BUFFER4_WEBGL: u32 = 0x8829;

    /// `WEBGL_draw_buffers.DRAW_BUFFER5_WEBGL`.
    pub const DRAW_BUFFER5_WEBGL: u32 = 0x882A;

    /// `WEBGL_draw_buffers.DRAW_BUFFER6_WEBGL`.
    pub const DRAW_BUFFER6_WEBGL: u32 = 0x882B;

    /// `WEBGL_draw_buffers.DRAW_BUFFER7_WEBGL`.
    pub const DRAW_BUFFER7_WEBGL: u32 = 0x882C;

    /// `WEBGL_draw_buffers.DRAW_BUFFER8_WEBGL`.
    pub const DRAW_BUFFER8_WEBGL: u32 = 0x882D;

    /// `WEBGL_draw_buffers.DRAW_BUFFER9_WEBGL`.
    pub const DRAW_BUFFER9_WEBGL: u32 = 0x882E;

    /// `WEBGL_draw_buffers.DRAW_BUFFER10_WEBGL`.
    pub const DRAW_BUFFER10_WEBGL: u32 = 0x882F;

    /// `WEBGL_draw_buffers.DRAW_BUFFER11_WEBGL`.
    pub const DRAW_BUFFER11_WEBGL: u32 = 0x8830;

    /// `WEBGL_draw_buffers.DRAW_BUFFER12_WEBGL`.
    pub const DRAW_BUFFER12_WEBGL: u32 = 0x8831;

    /// `WEBGL_draw_buffers.DRAW_BUFFER13_WEBGL`.
    pub const DRAW_BUFFER13_WEBGL: u32 = 0x8832;

    /// `WEBGL_draw_buffers.DRAW_BUFFER14_WEBGL`.
    pub const DRAW_BUFFER14_WEBGL: u32 = 0x8833;

    /// `WEBGL_draw_buffers.DRAW_BUFFER15_WEBGL`.
    pub const DRAW_BUFFER15_WEBGL: u32 = 0x8834;

    /// `WEBGL_draw_buffers.MAX_COLOR_ATTACHMENTS_WEBGL`.
    pub const MAX_COLOR_ATTACHMENTS_WEBGL: u32 = 0x8CDF;

    /// `WEBGL_draw_buffers.MAX_DRAW_BUFFERS_WEBGL`.
    pub const MAX_DRAW_BUFFERS_WEBGL: u32 = 0x8824;
}
