//! SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//!
//! Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
//! `pixi run generate:apple` writes it again; never edit it.

use crate::apple::available::{
    Since26_0, Since26_4, SinceIos26_0Catalyst26_0, SinceMacos15_2Ios18_2Catalyst18_2,
    SinceMacos26_0Ios18_0Catalyst18_0,
};
use crate::apple::core_graphics::{
    CgAffineTransform, CgColor, CgImage, CgLineCap, CgLineJoin, CgMutablePath, CgPath, CgPoint,
    CgRect, CgSize, CgVector,
};
use crate::apple::foundation::{
    AttributeScopesFoundationAttributes, AttributedString, AttributedSubstring, Bundle, Calendar,
    Date, DateInterval, FileWrapper, Locale, LocaleLanguage, LocaleNumberingSystem,
    LocalizedStringResource, TimeZone, UndoManager, Url,
};
use crate::apple::host::{Absent, MainThread, Platform};

include!("accessibility_action_category.rs");
include!("part_1.rs");
include!("part_2.rs");
include!("part_3.rs");
include!("accessibility_zoom_gesture_action_direction.rs");
include!("part_5.rs");
include!("part_6.rs");
include!("part_7.rs");
include!("part_8.rs");
include!("any_gradient.rs");
include!("part_10.rs");
include!("part_11.rs");
include!("part_12.rs");
include!("part_13.rs");
include!("part_14.rs");
include!("button_toggle_style.rs");
include!("part_16.rs");
include!("part_17.rs");
include!("part_18.rs");
include!("color_rendering_mode.rs");
include!("command_group_placement.rs");
include!("container_background_placement.rs");
include!("part_22.rs");
include!("date_picker_components.rs");
include!("default_focus_evaluation_priority.rs");
include!("default_share_link_label.rs");
include!("part_26.rs");
include!("part_27.rs");
include!("part_28.rs");
include!("part_29.rs");
include!("part_30.rs");
include!("part_31.rs");
include!("part_32.rs");
include!("part_33.rs");
include!("part_34.rs");
include!("part_35.rs");
include!("part_36.rs");
include!("part_37.rs");
include!("part_38.rs");
include!("file_document_read_configuration.rs");
include!("focused_values.rs");
include!("part_41.rs");
include!("font_text_style.rs");
include!("part_43.rs");
include!("gauge_style_configuration_label.rs");
include!("part_45.rs");
include!("part_46.rs");
include!("part_47.rs");
include!("part_48.rs");
include!("graphics_context_filter.rs");
include!("part_50.rs");
include!("part_51.rs");
include!("part_52.rs");
include!("h_stack_layout.rs");
include!("part_54.rs");
include!("icon_only_label_style.rs");
include!("image_dynamic_range.rs");
include!("inline_picker_style.rs");
include!("part_58.rs");
include!("keyboard_shortcut.rs");
include!("part_60.rs");
include!("lift_hover_effect.rs");
include!("part_62.rs");
include!("part_63.rs");
include!("part_64.rs");
include!("part_65.rs");
include!("part_66.rs");
include!("part_67.rs");
include!("new_document_action.rs");
include!("on_insert_table_row_modifier.rs");
include!("open_window_action.rs");
include!("part_71.rs");
include!("part_72.rs");
include!("part_73.rs");
include!("part_74.rs");
include!("periodic_timeline_schedule_entries.rs");
include!("pointer_style.rs");
include!("presentation_background_interaction.rs");
include!("part_78.rs");
include!("part_79.rs");
include!("proposed_view_size.rs");
include!("part_81.rs");
include!("rotate_gesture.rs");
include!("part_83.rs");
include!("part_84.rs");
include!("scroll_geometry.rs");
include!("scroll_phase_change_context.rs");
include!("part_87.rs");
include!("search_field_placement_navigation_bar_drawer_display_mode.rs");
include!("search_unavailable_content_actions.rs");
include!("part_90.rs");
include!("shader.rs");
include!("part_92.rs");
include!("size_dependent_text_variant.rs");
include!("part_94.rs");
include!("spatial_tap_gesture_value.rs");
include!("part_96.rs");
include!("part_97.rs");
include!("part_98.rs");
include!("system_format_style_date_reference.rs");
include!("part_100.rs");
include!("part_101.rs");
include!("part_102.rs");
include!("part_103.rs");
include!("text_case.rs");
include!("part_105.rs");
include!("text_layout_key_anchored_layout.rs");
include!("part_107.rs");
include!("part_108.rs");
include!("part_109.rs");
include!("toolbar_item_placement.rs");
include!("toolbar_placement.rs");
include!("part_112.rs");
include!("part_113.rs");
include!("unified_compact_window_toolbar_style.rs");
include!("part_115.rs");
include!("vertical_direction_set.rs");
include!("part_117.rs");
include!("part_118.rs");
include!("window_level.rs");
include!("window_resizability.rs");
