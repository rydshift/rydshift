// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.UNSIGNALED`.
    pub const UNSIGNALED: u32 = 0x9118;

    /// `WebGL2RenderingContext.SIGNALED`.
    pub const SIGNALED: u32 = 0x9119;

    /// `WebGL2RenderingContext.ALREADY_SIGNALED`.
    pub const ALREADY_SIGNALED: u32 = 0x911A;

    /// `WebGL2RenderingContext.TIMEOUT_EXPIRED`.
    pub const TIMEOUT_EXPIRED: u32 = 0x911B;

    /// `WebGL2RenderingContext.CONDITION_SATISFIED`.
    pub const CONDITION_SATISFIED: u32 = 0x911C;

    /// `WebGL2RenderingContext.WAIT_FAILED`.
    pub const WAIT_FAILED: u32 = 0x911D;

    /// `WebGL2RenderingContext.SYNC_FLUSH_COMMANDS_BIT`.
    pub const SYNC_FLUSH_COMMANDS_BIT: u32 = 0x00000001;

    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_DIVISOR`.
    pub const VERTEX_ATTRIB_ARRAY_DIVISOR: u32 = 0x88FE;

    /// `WebGL2RenderingContext.ANY_SAMPLES_PASSED`.
    pub const ANY_SAMPLES_PASSED: u32 = 0x8C2F;

    /// `WebGL2RenderingContext.ANY_SAMPLES_PASSED_CONSERVATIVE`.
    pub const ANY_SAMPLES_PASSED_CONSERVATIVE: u32 = 0x8D6A;

    /// `WebGL2RenderingContext.SAMPLER_BINDING`.
    pub const SAMPLER_BINDING: u32 = 0x8919;

    /// `WebGL2RenderingContext.RGB10_A2UI`.
    pub const RGB10_A2UI: u32 = 0x906F;

    /// `WebGL2RenderingContext.INT_2_10_10_10_REV`.
    pub const INT_2_10_10_10_REV: u32 = 0x8D9F;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK`.
    pub const TRANSFORM_FEEDBACK: u32 = 0x8E22;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_PAUSED`.
    pub const TRANSFORM_FEEDBACK_PAUSED: u32 = 0x8E23;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_ACTIVE`.
    pub const TRANSFORM_FEEDBACK_ACTIVE: u32 = 0x8E24;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_BINDING`.
    pub const TRANSFORM_FEEDBACK_BINDING: u32 = 0x8E25;

    /// `WebGL2RenderingContext.TEXTURE_IMMUTABLE_FORMAT`.
    pub const TEXTURE_IMMUTABLE_FORMAT: u32 = 0x912F;

    /// `WebGL2RenderingContext.MAX_ELEMENT_INDEX`.
    pub const MAX_ELEMENT_INDEX: u32 = 0x8D6B;

    /// `WebGL2RenderingContext.TEXTURE_IMMUTABLE_LEVELS`.
    pub const TEXTURE_IMMUTABLE_LEVELS: u32 = 0x82DF;

    /// `WebGL2RenderingContext.TIMEOUT_IGNORED`.
    pub const TIMEOUT_IGNORED: i64 = -1;

    /// `WebGL2RenderingContext.MAX_CLIENT_WAIT_TIMEOUT_WEBGL`.
    pub const MAX_CLIENT_WAIT_TIMEOUT_WEBGL: u32 = 0x9247;
}
