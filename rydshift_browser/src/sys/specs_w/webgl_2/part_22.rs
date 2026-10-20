// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.RG16F`.
    pub const RG16F: u32 = 0x822F;

    /// `WebGL2RenderingContext.RG32F`.
    pub const RG32F: u32 = 0x8230;

    /// `WebGL2RenderingContext.R8I`.
    pub const R8I: u32 = 0x8231;

    /// `WebGL2RenderingContext.R8UI`.
    pub const R8UI: u32 = 0x8232;

    /// `WebGL2RenderingContext.R16I`.
    pub const R16I: u32 = 0x8233;

    /// `WebGL2RenderingContext.R16UI`.
    pub const R16UI: u32 = 0x8234;

    /// `WebGL2RenderingContext.R32I`.
    pub const R32I: u32 = 0x8235;

    /// `WebGL2RenderingContext.R32UI`.
    pub const R32UI: u32 = 0x8236;

    /// `WebGL2RenderingContext.RG8I`.
    pub const RG8I: u32 = 0x8237;

    /// `WebGL2RenderingContext.RG8UI`.
    pub const RG8UI: u32 = 0x8238;

    /// `WebGL2RenderingContext.RG16I`.
    pub const RG16I: u32 = 0x8239;

    /// `WebGL2RenderingContext.RG16UI`.
    pub const RG16UI: u32 = 0x823A;

    /// `WebGL2RenderingContext.RG32I`.
    pub const RG32I: u32 = 0x823B;

    /// `WebGL2RenderingContext.RG32UI`.
    pub const RG32UI: u32 = 0x823C;

    /// `WebGL2RenderingContext.VERTEX_ARRAY_BINDING`.
    pub const VERTEX_ARRAY_BINDING: u32 = 0x85B5;

    /// `WebGL2RenderingContext.R8_SNORM`.
    pub const R8_SNORM: u32 = 0x8F94;

    /// `WebGL2RenderingContext.RG8_SNORM`.
    pub const RG8_SNORM: u32 = 0x8F95;

    /// `WebGL2RenderingContext.RGB8_SNORM`.
    pub const RGB8_SNORM: u32 = 0x8F96;

    /// `WebGL2RenderingContext.RGBA8_SNORM`.
    pub const RGBA8_SNORM: u32 = 0x8F97;

    /// `WebGL2RenderingContext.SIGNED_NORMALIZED`.
    pub const SIGNED_NORMALIZED: u32 = 0x8F9C;

    /// `WebGL2RenderingContext.COPY_READ_BUFFER`.
    pub const COPY_READ_BUFFER: u32 = 0x8F36;

    /// `WebGL2RenderingContext.COPY_WRITE_BUFFER`.
    pub const COPY_WRITE_BUFFER: u32 = 0x8F37;

    /// `WebGL2RenderingContext.COPY_READ_BUFFER_BINDING`.
    pub const COPY_READ_BUFFER_BINDING: u32 = 0x8F36;

    /// `WebGL2RenderingContext.COPY_WRITE_BUFFER_BINDING`.
    pub const COPY_WRITE_BUFFER_BINDING: u32 = 0x8F37;

    /// `WebGL2RenderingContext.UNIFORM_BUFFER`.
    pub const UNIFORM_BUFFER: u32 = 0x8A11;

    /// `WebGL2RenderingContext.UNIFORM_BUFFER_BINDING`.
    pub const UNIFORM_BUFFER_BINDING: u32 = 0x8A28;

    /// `WebGL2RenderingContext.UNIFORM_BUFFER_START`.
    pub const UNIFORM_BUFFER_START: u32 = 0x8A29;

    /// `WebGL2RenderingContext.UNIFORM_BUFFER_SIZE`.
    pub const UNIFORM_BUFFER_SIZE: u32 = 0x8A2A;

    /// `WebGL2RenderingContext.MAX_VERTEX_UNIFORM_BLOCKS`.
    pub const MAX_VERTEX_UNIFORM_BLOCKS: u32 = 0x8A2B;

    /// `WebGL2RenderingContext.MAX_FRAGMENT_UNIFORM_BLOCKS`.
    pub const MAX_FRAGMENT_UNIFORM_BLOCKS: u32 = 0x8A2D;

    /// `WebGL2RenderingContext.MAX_COMBINED_UNIFORM_BLOCKS`.
    pub const MAX_COMBINED_UNIFORM_BLOCKS: u32 = 0x8A2E;

    /// `WebGL2RenderingContext.MAX_UNIFORM_BUFFER_BINDINGS`.
    pub const MAX_UNIFORM_BUFFER_BINDINGS: u32 = 0x8A2F;

    /// `WebGL2RenderingContext.MAX_UNIFORM_BLOCK_SIZE`.
    pub const MAX_UNIFORM_BLOCK_SIZE: u32 = 0x8A30;

    /// `WebGL2RenderingContext.MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS`.
    pub const MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS: u32 = 0x8A31;

    /// `WebGL2RenderingContext.MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS`.
    pub const MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS: u32 = 0x8A33;

    /// `WebGL2RenderingContext.UNIFORM_BUFFER_OFFSET_ALIGNMENT`.
    pub const UNIFORM_BUFFER_OFFSET_ALIGNMENT: u32 = 0x8A34;

    /// `WebGL2RenderingContext.ACTIVE_UNIFORM_BLOCKS`.
    pub const ACTIVE_UNIFORM_BLOCKS: u32 = 0x8A36;

    /// `WebGL2RenderingContext.UNIFORM_TYPE`.
    pub const UNIFORM_TYPE: u32 = 0x8A37;

    /// `WebGL2RenderingContext.UNIFORM_SIZE`.
    pub const UNIFORM_SIZE: u32 = 0x8A38;

    /// `WebGL2RenderingContext.UNIFORM_BLOCK_INDEX`.
    pub const UNIFORM_BLOCK_INDEX: u32 = 0x8A3A;

    /// `WebGL2RenderingContext.UNIFORM_OFFSET`.
    pub const UNIFORM_OFFSET: u32 = 0x8A3B;

    /// `WebGL2RenderingContext.UNIFORM_ARRAY_STRIDE`.
    pub const UNIFORM_ARRAY_STRIDE: u32 = 0x8A3C;

    /// `WebGL2RenderingContext.UNIFORM_MATRIX_STRIDE`.
    pub const UNIFORM_MATRIX_STRIDE: u32 = 0x8A3D;

    /// `WebGL2RenderingContext.UNIFORM_IS_ROW_MAJOR`.
    pub const UNIFORM_IS_ROW_MAJOR: u32 = 0x8A3E;

    /// `WebGL2RenderingContext.UNIFORM_BLOCK_BINDING`.
    pub const UNIFORM_BLOCK_BINDING: u32 = 0x8A3F;

    /// `WebGL2RenderingContext.UNIFORM_BLOCK_DATA_SIZE`.
    pub const UNIFORM_BLOCK_DATA_SIZE: u32 = 0x8A40;

    /// `WebGL2RenderingContext.UNIFORM_BLOCK_ACTIVE_UNIFORMS`.
    pub const UNIFORM_BLOCK_ACTIVE_UNIFORMS: u32 = 0x8A42;

    /// `WebGL2RenderingContext.UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES`.
    pub const UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES: u32 = 0x8A43;

    /// `WebGL2RenderingContext.UNIFORM_BLOCK_REFERENCED_BY_VERTEX_SHADER`.
    pub const UNIFORM_BLOCK_REFERENCED_BY_VERTEX_SHADER: u32 = 0x8A44;

    /// `WebGL2RenderingContext.UNIFORM_BLOCK_REFERENCED_BY_FRAGMENT_SHADER`.
    pub const UNIFORM_BLOCK_REFERENCED_BY_FRAGMENT_SHADER: u32 = 0x8A46;

    /// `WebGL2RenderingContext.INVALID_INDEX`.
    pub const INVALID_INDEX: u32 = 0xFFFFFFFF;

    /// `WebGL2RenderingContext.MAX_VERTEX_OUTPUT_COMPONENTS`.
    pub const MAX_VERTEX_OUTPUT_COMPONENTS: u32 = 0x9122;

    /// `WebGL2RenderingContext.MAX_FRAGMENT_INPUT_COMPONENTS`.
    pub const MAX_FRAGMENT_INPUT_COMPONENTS: u32 = 0x9125;

    /// `WebGL2RenderingContext.MAX_SERVER_WAIT_TIMEOUT`.
    pub const MAX_SERVER_WAIT_TIMEOUT: u32 = 0x9111;

    /// `WebGL2RenderingContext.OBJECT_TYPE`.
    pub const OBJECT_TYPE: u32 = 0x9112;

    /// `WebGL2RenderingContext.SYNC_CONDITION`.
    pub const SYNC_CONDITION: u32 = 0x9113;

    /// `WebGL2RenderingContext.SYNC_STATUS`.
    pub const SYNC_STATUS: u32 = 0x9114;

    /// `WebGL2RenderingContext.SYNC_FLAGS`.
    pub const SYNC_FLAGS: u32 = 0x9115;

    /// `WebGL2RenderingContext.SYNC_FENCE`.
    pub const SYNC_FENCE: u32 = 0x9116;

    /// `WebGL2RenderingContext.SYNC_GPU_COMMANDS_COMPLETE`.
    pub const SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
}
