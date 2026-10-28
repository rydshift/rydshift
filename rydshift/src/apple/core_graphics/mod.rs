//! CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//!
//! Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
//! `pixi run generate:apple` writes it again; never edit it.

use crate::apple::available::Since26_0;
use crate::apple::host::{Absent, Platform};

include!("cg_affine_transform.rs");
include!("cg_bitmap_layout.rs");
include!("part_2.rs");
include!("cg_color_conversion_info_transform_type.rs");
include!("part_4.rs");
include!("part_5.rs");
include!("part_6.rs");
include!("part_7.rs");
include!("part_8.rs");
include!("part_9.rs");
include!("cg_data_provider_direct_callbacks.rs");
include!("part_11.rs");
include!("part_12.rs");
include!("part_13.rs");
include!("cg_font_post_script_format.rs");
include!("part_15.rs");
include!("cg_image_alpha_info.rs");
include!("cg_mutable_path.rs");
include!("part_18.rs");
include!("cg_path_fill_rule.rs");
include!("part_20.rs");
include!("part_21.rs");
include!("part_22.rs");
include!("cgpdf_array_ref.rs");
include!("cgpdf_page.rs");
include!("cgpdf_tag_type.rs");
include!("cgps_converter_callbacks.rs");
include!("sinh.rs");
include!("cg_point_equal_to_point.rs");
include!("cg_rect_make.rs");
include!("cg_display_pixels_high.rs");
include!("cg_color_space_create_extended_linearized.rs");
include!("cgpdf_array_get_count.rs");
include!("cg_affine_transform_make_rotation.rs");
