// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `WebGl2RenderingContext::compressed_tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lsizei_and_g_lintptr`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexSubImage2DImageSizeOffsetArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub image_size: i32,
    pub offset: i64,
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexSubImage2DSrcDataArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub src_data: &'a [u8],
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view_and_unsigned_long_long`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexSubImage2DSrcDataSrcOffsetArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub src_data: &'a [u8],
    pub src_offset: u64,
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view_and_unsigned_long_long_and_g_luint`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexSubImage2DSrcDataSrcOffsetSrcLengthOverrideArguments<
    'a,
> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub src_data: &'a [u8],
    pub src_offset: u64,
    pub src_length_override: u32,
}

/// The arguments of `WebGl2RenderingContext::read_pixels_with_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextReadPixelsDstDataArguments<'a> {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub type_: u32,
    pub dst_data: Option<&'a [u8]>,
}

/// The arguments of `WebGl2RenderingContext::read_pixels_with_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_g_lintptr`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextReadPixelsOffsetArguments {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub type_: u32,
    pub offset: i64,
}

/// The arguments of `WebGl2RenderingContext::read_pixels_with_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view_and_unsigned_long_long`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextReadPixelsDstDataDstOffsetArguments<'a> {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub type_: u32,
    pub dst_data: &'a [u8],
    pub dst_offset: u64,
}
