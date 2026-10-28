// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `WebGl2RenderingContext::tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexSubImage3DSrcDataArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub format: u32,
    pub type_: u32,
    pub src_data: Option<&'a [u8]>,
}

/// The arguments of `WebGl2RenderingContext::tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view_and_unsigned_long_long`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexSubImage3DSrcDataSrcOffsetArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub format: u32,
    pub type_: u32,
    pub src_data: Option<&'a [u8]>,
    pub src_offset: u64,
}

/// The arguments of `WebGl2RenderingContext::copy_tex_sub_image_3_d`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCopyTexSubImage3DArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_image_3_d_with_g_lenum_and_g_lint_and_g_lenum_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lsizei_and_g_lintptr`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexImage3DImageSizeOffsetArguments {
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub border: i32,
    pub image_size: i32,
    pub offset: i64,
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_image_3_d_with_g_lenum_and_g_lint_and_g_lenum_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexImage3DSrcDataArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub border: i32,
    pub src_data: &'a [u8],
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_image_3_d_with_g_lenum_and_g_lint_and_g_lenum_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_array_buffer_view_and_unsigned_long_long`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexImage3DSrcDataSrcOffsetArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub border: i32,
    pub src_data: &'a [u8],
    pub src_offset: u64,
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_image_3_d_with_g_lenum_and_g_lint_and_g_lenum_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_array_buffer_view_and_unsigned_long_long_and_g_luint`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexImage3DSrcDataSrcOffsetSrcLengthOverrideArguments<'a>
{
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub border: i32,
    pub src_data: &'a [u8],
    pub src_offset: u64,
    pub src_length_override: u32,
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lsizei_and_g_lintptr`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexSubImage3DImageSizeOffsetArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub format: u32,
    pub image_size: i32,
    pub offset: i64,
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexSubImage3DSrcDataArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub format: u32,
    pub src_data: &'a [u8],
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view_and_unsigned_long_long`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexSubImage3DSrcDataSrcOffsetArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub format: u32,
    pub src_data: &'a [u8],
    pub src_offset: u64,
}

/// The arguments of `WebGl2RenderingContext::compressed_tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_array_buffer_view_and_unsigned_long_long_and_g_luint`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextCompressedTexSubImage3DSrcDataSrcOffsetSrcLengthOverrideArguments<
    'a,
> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub format: u32,
    pub src_data: &'a [u8],
    pub src_offset: u64,
    pub src_length_override: u32,
}

/// The arguments of `WebGl2RenderingContext::tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexImage2DWidthHeightBorderPixelsArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub width: i32,
    pub height: i32,
    pub border: i32,
    pub format: u32,
    pub type_: u32,
    pub pixels: Option<&'a [u8]>,
}
