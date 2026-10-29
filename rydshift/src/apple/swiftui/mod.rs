//! SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//!
//! Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
//! `pixi run generate:apple` writes it again; never edit it.

use std::marker::PhantomData;

use crate::apple::available::{
    Since26_0, Since26_4, SinceIos18_1Catalyst18_1, SinceIos26_0Catalyst26_0,
    SinceMacos15_0Ios26_0Catalyst18_0, SinceMacos15_2Ios18_2Catalyst18_2, SinceMacos15_4,
    SinceMacos15_4Ios18_4Catalyst18_4, SinceMacos26_0, SinceMacos26_0Ios18_0Catalyst18_0,
};
use crate::apple::core_graphics::{
    CgAffineTransform, CgColor, CgImage, CgLineCap, CgLineJoin, CgMutablePath, CgPath, CgPoint,
    CgRect, CgSize, CgVector,
};
use crate::apple::foundation::{
    AttributeScopesFoundationAttributes, AttributedString, AttributedSubstring, Bundle, Calendar,
    Date, DateInterval, FileWrapper, Locale, LocaleLanguage, LocaleNumberingSystem,
    LocalizedStringResource, Predicate, SwiftString, TimeZone, UndoManager, Url, UserDefaults,
};
use crate::apple::host::{Absent, Error, MainThread, Platform};
use crate::apple::task::Pending;

include!("accessibility_action_category.rs");
include!("part_1.rs");
include!("part_2.rs");
include!("part_3.rs");
include!("part_4.rs");
include!("accessory_circular_gauge_style.rs");
include!("part_6.rs");
include!("part_7.rs");
include!("part_8.rs");
include!("part_9.rs");
include!("animation_completion_criteria.rs");
include!("any_shape.rs");
include!("app_storage.rs");
include!("automatic_labeled_content_style.rs");
include!("axis.rs");
include!("part_15.rs");
include!("blur_replace_transition_configuration.rs");
include!("part_17.rs");
include!("part_18.rs");
include!("capsule.rs");
include!("part_20.rs");
include!("part_21.rs");
include!("part_22.rs");
include!("color_picker.rs");
include!("color_rgb_color_space.rs");
include!("part_25.rs");
include!("part_26.rs");
include!("part_27.rs");
include!("part_28.rs");
include!("part_29.rs");
include!("part_30.rs");
include!("part_31.rs");
include!("default_window_visibility_toggle_label.rs");
include!("disclosure_group_style_configuration_label.rs");
include!("part_34.rs");
include!("part_35.rs");
include!("part_36.rs");
include!("edit_button.rs");
include!("empty_commands.rs");
include!("part_39.rs");
include!("part_40.rs");
include!("part_41.rs");
include!("part_42.rs");
include!("part_43.rs");
include!("part_44.rs");
include!("part_45.rs");
include!("part_46.rs");
include!("part_47.rs");
include!("part_48.rs");
include!("part_49.rs");
include!("part_50.rs");
include!("part_51.rs");
include!("gauge.rs");
include!("gauge_style_configuration_maximum_value_label.rs");
include!("part_54.rs");
include!("part_55.rs");
include!("part_56.rs");
include!("graphics_context_blend_mode.rs");
include!("part_58.rs");
include!("part_59.rs");
include!("graphics_context_resolved_text.rs");
include!("part_61.rs");
include!("group.rs");
include!("grouped_form_style.rs");
include!("hand_gesture_shortcut.rs");
include!("horizontal_direction.rs");
include!("identity_transition.rs");
include!("image_dynamic_range.rs");
include!("inline_picker_style.rs");
include!("key_equivalent.rs");
include!("part_70.rs");
include!("part_71.rs");
include!("labeled_content_style_configuration_content.rs");
include!("part_73.rs");
include!("lift_hover_effect.rs");
include!("part_75.rs");
include!("part_76.rs");
include!("part_77.rs");
include!("material_active_appearance.rs");
include!("part_79.rs");
include!("part_80.rs");
include!("named_coordinate_space.rs");
include!("part_82.rs");
include!("navigation_split_view_style_configuration.rs");
include!("part_84.rs");
include!("open_settings_action.rs");
include!("part_86.rs");
include!("part_87.rs");
include!("part_88.rs");
include!("part_89.rs");
include!("part_90.rs");
include!("periodic_timeline_schedule_entries.rs");
include!("part_92.rs");
include!("part_93.rs");
include!("part_94.rs");
include!("part_95.rs");
include!("part_96.rs");
include!("pull_down_menu_bar_extra_style.rs");
include!("part_98.rs");
include!("rotate_gesture.rs");
include!("part_100.rs");
include!("scene.rs");
include!("scene_builder.rs");
include!("scroll_bounce_behavior.rs");
include!("part_104.rs");
include!("part_105.rs");
include!("part_106.rs");
include!("scroll_view_proxy.rs");
include!("search_suggestions_placement.rs");
include!("part_109.rs");
include!("sensory_feedback.rs");
include!("settings.rs");
include!("part_112.rs");
include!("part_113.rs");
include!("slider.rs");
include!("part_115.rs");
include!("spatial_tap_gesture_value.rs");
include!("part_117.rs");
include!("part_118.rs");
include!("subview.rs");
include!("part_120.rs");
include!("part_121.rs");
include!("part_122.rs");
include!("table_column_alignment.rs");
include!("part_124.rs");
include!("part_125.rs");
include!("text_editor.rs");
include!("part_127.rs");
include!("text_layout_key_anchored_layout.rs");
include!("text_layout_typographic_bounds.rs");
include!("text_scale.rs");
include!("part_131.rs");
include!("toolbar_content.rs");
include!("part_133.rs");
include!("part_134.rs");
include!("part_135.rs");
include!("transition_properties.rs");
include!("part_137.rs");
include!("part_138.rs");
include!("part_139.rs");
include!("v_split_view.rs");
include!("part_141.rs");
include!("view.rs");
include!("view_aligned_scroll_target_behavior.rs");
include!("part_144.rs");
include!("widget_bundle.rs");
include!("window_group.rs");
include!("part_147.rs");
include!("part_148.rs");
include!("writing_tools_behavior.rs");
