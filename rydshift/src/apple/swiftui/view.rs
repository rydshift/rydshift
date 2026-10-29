// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.View`, which a type conforms to itself, whose builder makes a tuple of them a `SwiftUI.TupleView` and `()` a `SwiftUI.EmptyView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "SwiftUI.View",
        tuple = "SwiftUI.TupleView",
        empty = "SwiftUI.EmptyView"
    )
)]
pub trait View: Sized {
    /// `SwiftUI.View.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl View;

    /// `SwiftUI.View.accessibilityValue(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityValue(_:isEnabled:)")
    )]
    fn accessibility_value_is_enabled_text(
        self,
        platform: Platform,
        value_description: &Text,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (value_description, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityValue(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityValue(_:isEnabled:)")
    )]
    fn accessibility_value_is_enabled_localized_string_key(
        self,
        platform: Platform,
        value_key: &LocalizedStringKey,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (value_key, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityValue(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityValue(_:isEnabled:)")
    )]
    fn accessibility_value_is_enabled_localized_string_resource(
        self,
        platform: Platform,
        value_resource: &LocalizedStringResource,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (value_resource, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityValue(_:)"))]
    fn accessibility_value_text(self, platform: Platform, value_description: &Text) -> SomeView {
        let _ = value_description;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityValue(_:)"))]
    fn accessibility_value_localized_string_key(
        self,
        platform: Platform,
        value_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = value_key;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityValue(_:)"))]
    fn accessibility_value_localized_string_resource(
        self,
        platform: Platform,
        value_resource: &LocalizedStringResource,
    ) -> SomeView {
        let _ = value_resource;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityShowsLargeContentViewer()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityShowsLargeContentViewer()")
    )]
    fn accessibility_shows_large_content_viewer(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.navigationSplitViewColumnWidth(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "navigationSplitViewColumnWidth(_:)")
    )]
    fn navigation_split_view_column_width(self, platform: Platform, width: f64) -> SomeView {
        let _ = width;
        platform.never()
    }

    /// `SwiftUI.View.navigationSplitViewColumnWidth(min:ideal:max:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "navigationSplitViewColumnWidth(min:ideal:max:)",
            measured = "min",
            measured = "max"
        )
    )]
    fn navigation_split_view_column_width_min_ideal_max(
        self,
        platform: Platform,
        min: Option<f64>,
        ideal: f64,
        max: Option<f64>,
    ) -> SomeView {
        let _ = (min, ideal, max);
        platform.never()
    }

    /// `SwiftUI.View.handGestureShortcut(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "handGestureShortcut(_:isEnabled:)")
    )]
    fn hand_gesture_shortcut(
        self,
        platform: Platform,
        shortcut: &HandGestureShortcut,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (shortcut, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.sliderThumbVisibility(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "sliderThumbVisibility(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn slider_thumb_visibility(
        self,
        platform: Platform,
        since: Since26_0,
        visibility: Visibility,
    ) -> SomeView {
        let _ = (since, visibility);
        platform.never()
    }

    /// `SwiftUI.View.scenePadding(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scenePadding(_:)"))]
    fn scene_padding(self, platform: Platform, edges: &EdgeSet) -> SomeView {
        let _ = edges;
        platform.never()
    }

    /// `SwiftUI.View.scenePadding(_:edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scenePadding(_:edges:)"))]
    fn scene_padding_edges(
        self,
        platform: Platform,
        padding: &ScenePadding,
        edges: &EdgeSet,
    ) -> SomeView {
        let _ = (padding, edges);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityLabel(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLabel(_:isEnabled:)")
    )]
    fn accessibility_label_is_enabled_text(
        self,
        platform: Platform,
        label: &Text,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (label, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityLabel(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLabel(_:isEnabled:)")
    )]
    fn accessibility_label_is_enabled_localized_string_key(
        self,
        platform: Platform,
        label_key: &LocalizedStringKey,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (label_key, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityLabel(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLabel(_:isEnabled:)")
    )]
    fn accessibility_label_is_enabled_localized_string_resource(
        self,
        platform: Platform,
        label: &LocalizedStringResource,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (label, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel(_:)"))]
    fn accessibility_label_text(self, platform: Platform, label: &Text) -> SomeView {
        let _ = label;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel(_:)"))]
    fn accessibility_label_localized_string_key(
        self,
        platform: Platform,
        label_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = label_key;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel(_:)"))]
    fn accessibility_label_localized_string_resource(
        self,
        platform: Platform,
        label: &LocalizedStringResource,
    ) -> SomeView {
        let _ = label;
        platform.never()
    }

    /// `SwiftUI.View.listRowInsets(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "listRowInsets(_:)"))]
    fn list_row_insets(self, platform: Platform, insets: Option<&EdgeInsets>) -> SomeView {
        let _ = insets;
        platform.never()
    }

    /// `SwiftUI.View.dialogIcon(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dialogIcon(_:)"))]
    fn dialog_icon(self, platform: Platform, icon: Option<&Image>) -> SomeView {
        let _ = icon;
        platform.never()
    }

    /// `SwiftUI.View.dialogPreventsAppTermination(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "dialogPreventsAppTermination(_:)",
            available = "macOS 15.4"
        )
    )]
    fn dialog_prevents_app_termination(
        self,
        platform: Platform,
        since: SinceMacos15_4,
        prevents: Option<bool>,
    ) -> SomeView {
        let _ = (since, prevents);
        platform.never()
    }

    /// `SwiftUI.View.alternatingRowBackgrounds(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "alternatingRowBackgrounds(_:)", available = "macOS 15.0")
    )]
    fn alternating_row_backgrounds(
        self,
        platform: Platform,
        behavior: &AlternatingRowBackgroundBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.scrollTargetLayout(isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollTargetLayout(isEnabled:)")
    )]
    fn scroll_target_layout(self, platform: Platform, is_enabled: bool) -> SomeView {
        let _ = is_enabled;
        platform.never()
    }

    /// `SwiftUI.View.containerRelativeFrame(_:alignment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "containerRelativeFrame(_:alignment:)")
    )]
    fn container_relative_frame_alignment(
        self,
        platform: Platform,
        axes: &AxisSet,
        alignment: &Alignment,
    ) -> SomeView {
        let _ = (axes, alignment);
        platform.never()
    }

    /// `SwiftUI.View.containerRelativeFrame(_:count:span:spacing:alignment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "containerRelativeFrame(_:count:span:spacing:alignment:)")
    )]
    fn container_relative_frame_count_span_spacing_alignment(
        self,
        platform: Platform,
        axes: &AxisSet,
        count: isize,
        span: isize,
        spacing: f64,
        alignment: &Alignment,
    ) -> SomeView {
        let _ = (axes, count, span, spacing, alignment);
        platform.never()
    }

    /// `SwiftUI.View.writingToolsBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingToolsBehavior(_:)", main_actor)
    )]
    fn writing_tools_behavior(self, main: MainThread, behavior: &WritingToolsBehavior) -> SomeView {
        let _ = behavior;
        main.never()
    }

    /// `SwiftUI.View.accessibilityTextContentType(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityTextContentType(_:)")
    )]
    fn accessibility_text_content_type(
        self,
        platform: Platform,
        value: &AccessibilityTextContentType,
    ) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHeading(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHeading(_:)"))]
    fn accessibility_heading(
        self,
        platform: Platform,
        level: AccessibilityHeadingLevel,
    ) -> SomeView {
        let _ = level;
        platform.never()
    }

    /// `SwiftUI.View.allowsWindowActivationEvents(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "allowsWindowActivationEvents(_:)")
    )]
    fn allows_window_activation_events_option_bool(
        self,
        platform: Platform,
        value: Option<bool>,
    ) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.allowsWindowActivationEvents()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "allowsWindowActivationEvents()")
    )]
    fn allows_window_activation_events(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.invalidatableContent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidatableContent(_:)"))]
    fn invalidatable_content(self, platform: Platform, invalidatable: bool) -> SomeView {
        let _ = invalidatable;
        platform.never()
    }

    /// `SwiftUI.View.toolbarItemHidden(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toolbarItemHidden(_:)", available = "macOS 15.0")
    )]
    fn toolbar_item_hidden(self, platform: Platform, hidden: bool) -> SomeView {
        let _ = hidden;
        platform.never()
    }

    /// `SwiftUI.View.findNavigator(isPresented:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "findNavigator(isPresented:)",
            available = "macOS 26.0, iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn find_navigator(
        self,
        platform: Platform,
        since: SinceMacos26_0Ios18_0Catalyst18_0,
        is_presented: &Binding<bool>,
    ) -> SomeView {
        let _ = (since, is_presented);
        platform.never()
    }

    /// `SwiftUI.View.findDisabled(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "findDisabled(_:)",
            available = "macOS 26.0, iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn find_disabled(
        self,
        platform: Platform,
        since: SinceMacos26_0Ios18_0Catalyst18_0,
        is_disabled: bool,
    ) -> SomeView {
        let _ = (since, is_disabled);
        platform.never()
    }

    /// `SwiftUI.View.replaceDisabled(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "replaceDisabled(_:)",
            available = "macOS 26.0, iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn replace_disabled(
        self,
        platform: Platform,
        since: SinceMacos26_0Ios18_0Catalyst18_0,
        is_disabled: bool,
    ) -> SomeView {
        let _ = (since, is_disabled);
        platform.never()
    }

    /// `SwiftUI.View.speechAlwaysIncludesPunctuation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechAlwaysIncludesPunctuation(_:)")
    )]
    fn speech_always_includes_punctuation(self, platform: Platform, value: bool) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.speechSpellsOutCharacters(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechSpellsOutCharacters(_:)")
    )]
    fn speech_spells_out_characters(self, platform: Platform, value: bool) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.speechAdjustedPitch(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "speechAdjustedPitch(_:)"))]
    fn speech_adjusted_pitch(self, platform: Platform, value: f64) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.speechAnnouncementsQueued(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "speechAnnouncementsQueued(_:)")
    )]
    fn speech_announcements_queued(self, platform: Platform, value: bool) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.pointerVisibility(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "pointerVisibility(_:)", available = "macOS 15.0")
    )]
    fn pointer_visibility(self, platform: Platform, visibility: Visibility) -> SomeView {
        let _ = visibility;
        platform.never()
    }

    /// `SwiftUI.View.symbolEffectsRemoved(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symbolEffectsRemoved(_:)"))]
    fn symbol_effects_removed(self, platform: Platform, is_enabled: bool) -> SomeView {
        let _ = is_enabled;
        platform.never()
    }

    /// `SwiftUI.View.selectionDisabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectionDisabled(_:)"))]
    fn selection_disabled(self, platform: Platform, is_disabled: bool) -> SomeView {
        let _ = is_disabled;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHint(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHint(_:isEnabled:)")
    )]
    fn accessibility_hint_is_enabled_text(
        self,
        platform: Platform,
        hint: &Text,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (hint, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHint(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHint(_:isEnabled:)")
    )]
    fn accessibility_hint_is_enabled_localized_string_key(
        self,
        platform: Platform,
        hint_key: &LocalizedStringKey,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (hint_key, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHint(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHint(_:isEnabled:)")
    )]
    fn accessibility_hint_is_enabled_localized_string_resource(
        self,
        platform: Platform,
        hint: &LocalizedStringResource,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (hint, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHint(_:)"))]
    fn accessibility_hint_text(self, platform: Platform, hint: &Text) -> SomeView {
        let _ = hint;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHint(_:)"))]
    fn accessibility_hint_localized_string_key(
        self,
        platform: Platform,
        hint_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = hint_key;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHint(_:)"))]
    fn accessibility_hint_localized_string_resource(
        self,
        platform: Platform,
        hint: &LocalizedStringResource,
    ) -> SomeView {
        let _ = hint;
        platform.never()
    }

    /// `SwiftUI.View.flipsForRightToLeftLayoutDirection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "flipsForRightToLeftLayoutDirection(_:)")
    )]
    fn flips_for_right_to_left_layout_direction(
        self,
        platform: Platform,
        enabled: bool,
    ) -> SomeView {
        let _ = enabled;
        platform.never()
    }

    /// `SwiftUI.View.windowResizeAnchor(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowResizeAnchor(_:)", available = "macOS 26.0")
    )]
    fn window_resize_anchor(
        self,
        platform: Platform,
        since: SinceMacos26_0,
        anchor: Option<&UnitPoint>,
    ) -> SomeView {
        let _ = (since, anchor);
        platform.never()
    }

    /// `SwiftUI.View.menuOrder(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menuOrder(_:)"))]
    fn menu_order(self, platform: Platform, order: &MenuOrder) -> SomeView {
        let _ = order;
        platform.never()
    }

    /// `SwiftUI.View.contentMargins(_:_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contentMargins(_:_:for:)"))]
    fn content_margins_for_edge_set_edge_insets_content_margin_placement(
        self,
        platform: Platform,
        edges: &EdgeSet,
        insets: &EdgeInsets,
        placement: &ContentMarginPlacement,
    ) -> SomeView {
        let _ = (edges, insets, placement);
        platform.never()
    }

    /// `SwiftUI.View.contentMargins(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contentMargins(_:for:)"))]
    fn content_margins_for_f64_content_margin_placement(
        self,
        platform: Platform,
        length: f64,
        placement: &ContentMarginPlacement,
    ) -> SomeView {
        let _ = (length, placement);
        platform.never()
    }

    /// `SwiftUI.View.sectionIndexLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "sectionIndexLabel(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn section_index_label(
        self,
        platform: Platform,
        since: Since26_0,
        label: Option<&Text>,
    ) -> SomeView {
        let _ = (since, label);
        platform.never()
    }

    /// `SwiftUI.View.windowDismissBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowDismissBehavior(_:)", available = "macOS 15.0")
    )]
    fn window_dismiss_behavior(
        self,
        platform: Platform,
        behavior: &WindowInteractionBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.windowMinimizeBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowMinimizeBehavior(_:)", available = "macOS 15.0")
    )]
    fn window_minimize_behavior(
        self,
        platform: Platform,
        behavior: &WindowInteractionBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.windowResizeBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowResizeBehavior(_:)", available = "macOS 15.0")
    )]
    fn window_resize_behavior(
        self,
        platform: Platform,
        behavior: &WindowInteractionBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.windowFullScreenBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowFullScreenBehavior(_:)", available = "macOS 15.0")
    )]
    fn window_full_screen_behavior(
        self,
        platform: Platform,
        behavior: &WindowInteractionBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.presentationPreventsAppTermination(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "presentationPreventsAppTermination(_:)",
            available = "macOS 15.4"
        )
    )]
    fn presentation_prevents_app_termination(
        self,
        platform: Platform,
        since: SinceMacos15_4,
        prevents: Option<bool>,
    ) -> SomeView {
        let _ = (since, prevents);
        platform.never()
    }

    /// `SwiftUI.View.springLoadingBehavior(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "springLoadingBehavior(_:)"))]
    fn spring_loading_behavior(
        self,
        platform: Platform,
        behavior: &SpringLoadingBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.horizontalRadioGroupLayout()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "horizontalRadioGroupLayout()", available = "macOS 15.0")
    )]
    fn horizontal_radio_group_layout(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.searchable(text:placement:prompt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchable(text:placement:prompt:)")
    )]
    fn searchable_text_placement_prompt_option_text(
        self,
        platform: Platform,
        text: &Binding<SwiftString>,
        placement: &SearchFieldPlacement,
        prompt: Option<&Text>,
    ) -> SomeView {
        let _ = (text, placement, prompt);
        platform.never()
    }

    /// `SwiftUI.View.searchable(text:placement:prompt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchable(text:placement:prompt:)")
    )]
    fn searchable_text_placement_prompt_localized_string_key(
        self,
        platform: Platform,
        text: &Binding<SwiftString>,
        placement: &SearchFieldPlacement,
        prompt: &LocalizedStringKey,
    ) -> SomeView {
        let _ = (text, placement, prompt);
        platform.never()
    }

    /// `SwiftUI.View.searchable(text:placement:prompt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchable(text:placement:prompt:)")
    )]
    fn searchable_text_placement_prompt_localized_string_resource(
        self,
        platform: Platform,
        text: &Binding<SwiftString>,
        placement: &SearchFieldPlacement,
        prompt: &LocalizedStringResource,
    ) -> SomeView {
        let _ = (text, placement, prompt);
        platform.never()
    }

    /// `SwiftUI.View.searchable(text:isPresented:placement:prompt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchable(text:isPresented:placement:prompt:)")
    )]
    fn searchable_text_is_presented_placement_prompt_option_text(
        self,
        platform: Platform,
        text: &Binding<SwiftString>,
        is_presented: &Binding<bool>,
        placement: &SearchFieldPlacement,
        prompt: Option<&Text>,
    ) -> SomeView {
        let _ = (text, is_presented, placement, prompt);
        platform.never()
    }

    /// `SwiftUI.View.searchable(text:isPresented:placement:prompt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchable(text:isPresented:placement:prompt:)")
    )]
    fn searchable_text_is_presented_placement_prompt_localized_string_key(
        self,
        platform: Platform,
        text: &Binding<SwiftString>,
        is_presented: &Binding<bool>,
        placement: &SearchFieldPlacement,
        prompt: &LocalizedStringKey,
    ) -> SomeView {
        let _ = (text, is_presented, placement, prompt);
        platform.never()
    }

    /// `SwiftUI.View.searchable(text:isPresented:placement:prompt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchable(text:isPresented:placement:prompt:)")
    )]
    fn searchable_text_is_presented_placement_prompt_localized_string_resource(
        self,
        platform: Platform,
        text: &Binding<SwiftString>,
        is_presented: &Binding<bool>,
        placement: &SearchFieldPlacement,
        prompt: &LocalizedStringResource,
    ) -> SomeView {
        let _ = (text, is_presented, placement, prompt);
        platform.never()
    }

    /// `SwiftUI.View.writingToolsAffordanceVisibility(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "writingToolsAffordanceVisibility(_:)",
            main_actor,
            available = "macOS 15.4, iOS 18.4, macCatalyst 18.4"
        )
    )]
    fn writing_tools_affordance_visibility(
        self,
        main: MainThread,
        since: SinceMacos15_4Ios18_4Catalyst18_4,
        visibility: Visibility,
    ) -> SomeView {
        let _ = (since, visibility);
        main.never()
    }

    /// `SwiftUI.View.typeSelectEquivalent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "typeSelectEquivalent(_:)"))]
    fn type_select_equivalent_option_text(
        self,
        platform: Platform,
        text: Option<&Text>,
    ) -> SomeView {
        let _ = text;
        platform.never()
    }

    /// `SwiftUI.View.typeSelectEquivalent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "typeSelectEquivalent(_:)"))]
    fn type_select_equivalent_localized_string_key(
        self,
        platform: Platform,
        string_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = string_key;
        platform.never()
    }

    /// `SwiftUI.View.typeSelectEquivalent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "typeSelectEquivalent(_:)"))]
    fn type_select_equivalent_localized_string_resource(
        self,
        platform: Platform,
        string_resource: &LocalizedStringResource,
    ) -> SomeView {
        let _ = string_resource;
        platform.never()
    }

    /// `SwiftUI.View.listRowSeparator(_:edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "listRowSeparator(_:edges:)"))]
    fn list_row_separator(
        self,
        platform: Platform,
        visibility: Visibility,
        edges: &VerticalEdgeSet,
    ) -> SomeView {
        let _ = (visibility, edges);
        platform.never()
    }

    /// `SwiftUI.View.listRowSeparatorTint(_:edges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "listRowSeparatorTint(_:edges:)")
    )]
    fn list_row_separator_tint(
        self,
        platform: Platform,
        color: Option<&Color>,
        edges: &VerticalEdgeSet,
    ) -> SomeView {
        let _ = (color, edges);
        platform.never()
    }

    /// `SwiftUI.View.listSectionSeparator(_:edges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "listSectionSeparator(_:edges:)")
    )]
    fn list_section_separator(
        self,
        platform: Platform,
        visibility: Visibility,
        edges: &VerticalEdgeSet,
    ) -> SomeView {
        let _ = (visibility, edges);
        platform.never()
    }

    /// `SwiftUI.View.listSectionSeparatorTint(_:edges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "listSectionSeparatorTint(_:edges:)")
    )]
    fn list_section_separator_tint(
        self,
        platform: Platform,
        color: Option<&Color>,
        edges: &VerticalEdgeSet,
    ) -> SomeView {
        let _ = (color, edges);
        platform.never()
    }

    /// `SwiftUI.View.accessibilitySortPriority(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySortPriority(_:)")
    )]
    fn accessibility_sort_priority(self, platform: Platform, sort_priority: f64) -> SomeView {
        let _ = sort_priority;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogDefaultDirectory(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileDialogDefaultDirectory(_:)")
    )]
    fn file_dialog_default_directory(
        self,
        platform: Platform,
        default_directory: Option<&Url>,
    ) -> SomeView {
        let _ = default_directory;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogCustomizationID(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileDialogCustomizationID(_:)")
    )]
    fn file_dialog_customization_id(self, platform: Platform, id: &str) -> SomeView {
        let _ = id;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogMessage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileDialogMessage(_:)"))]
    fn file_dialog_message_option_text(
        self,
        platform: Platform,
        message: Option<&Text>,
    ) -> SomeView {
        let _ = message;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogMessage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileDialogMessage(_:)"))]
    fn file_dialog_message_localized_string_key(
        self,
        platform: Platform,
        message_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = message_key;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogMessage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileDialogMessage(_:)"))]
    fn file_dialog_message_localized_string_resource(
        self,
        platform: Platform,
        message_resource: &LocalizedStringResource,
    ) -> SomeView {
        let _ = message_resource;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogConfirmationLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileDialogConfirmationLabel(_:)")
    )]
    fn file_dialog_confirmation_label_option_text(
        self,
        platform: Platform,
        label: Option<&Text>,
    ) -> SomeView {
        let _ = label;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogConfirmationLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileDialogConfirmationLabel(_:)")
    )]
    fn file_dialog_confirmation_label_localized_string_key(
        self,
        platform: Platform,
        label_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = label_key;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogConfirmationLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileDialogConfirmationLabel(_:)")
    )]
    fn file_dialog_confirmation_label_localized_string_resource(
        self,
        platform: Platform,
        label: &LocalizedStringResource,
    ) -> SomeView {
        let _ = label;
        platform.never()
    }

    /// `SwiftUI.View.fileExporterFilenameLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileExporterFilenameLabel(_:)")
    )]
    fn file_exporter_filename_label_option_text(
        self,
        platform: Platform,
        label: Option<&Text>,
    ) -> SomeView {
        let _ = label;
        platform.never()
    }

    /// `SwiftUI.View.fileExporterFilenameLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileExporterFilenameLabel(_:)")
    )]
    fn file_exporter_filename_label_localized_string_key(
        self,
        platform: Platform,
        label_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = label_key;
        platform.never()
    }

    /// `SwiftUI.View.fileExporterFilenameLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileExporterFilenameLabel(_:)")
    )]
    fn file_exporter_filename_label_localized_string_resource(
        self,
        platform: Platform,
        label: &LocalizedStringResource,
    ) -> SomeView {
        let _ = label;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogURLEnabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fileDialogURLEnabled(_:)"))]
    fn file_dialog_url_enabled(self, platform: Platform, predicate: &Predicate<Url>) -> SomeView {
        let _ = predicate;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogImportsUnresolvedAliases(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileDialogImportsUnresolvedAliases(_:)")
    )]
    fn file_dialog_imports_unresolved_aliases(self, platform: Platform, imports: bool) -> SomeView {
        let _ = imports;
        platform.never()
    }

    /// `SwiftUI.View.fileDialogBrowserOptions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fileDialogBrowserOptions(_:)")
    )]
    fn file_dialog_browser_options(
        self,
        platform: Platform,
        options: &FileDialogBrowserOptions,
    ) -> SomeView {
        let _ = options;
        platform.never()
    }

    /// `SwiftUI.View.dialogSuppressionToggle(_:isSuppressed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dialogSuppressionToggle(_:isSuppressed:)")
    )]
    fn dialog_suppression_toggle_is_suppressed_localized_string_key_binding_bool(
        self,
        platform: Platform,
        title_key: &LocalizedStringKey,
        is_suppressed: &Binding<bool>,
    ) -> SomeView {
        let _ = (title_key, is_suppressed);
        platform.never()
    }

    /// `SwiftUI.View.dialogSuppressionToggle(_:isSuppressed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dialogSuppressionToggle(_:isSuppressed:)")
    )]
    fn dialog_suppression_toggle_is_suppressed_localized_string_resource_binding_bool(
        self,
        platform: Platform,
        title_resource: &LocalizedStringResource,
        is_suppressed: &Binding<bool>,
    ) -> SomeView {
        let _ = (title_resource, is_suppressed);
        platform.never()
    }

    /// `SwiftUI.View.dialogSuppressionToggle(_:isSuppressed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dialogSuppressionToggle(_:isSuppressed:)")
    )]
    fn dialog_suppression_toggle_is_suppressed_text_binding_bool(
        self,
        platform: Platform,
        label: &Text,
        is_suppressed: &Binding<bool>,
    ) -> SomeView {
        let _ = (label, is_suppressed);
        platform.never()
    }

    /// `SwiftUI.View.dialogSuppressionToggle(isSuppressed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dialogSuppressionToggle(isSuppressed:)")
    )]
    fn dialog_suppression_toggle_is_suppressed_binding_bool(
        self,
        platform: Platform,
        is_suppressed: &Binding<bool>,
    ) -> SomeView {
        let _ = is_suppressed;
        platform.never()
    }

    /// `SwiftUI.View.defaultAppStorage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultAppStorage(_:)"))]
    fn default_app_storage(self, platform: Platform, store: &UserDefaults) -> SomeView {
        let _ = store;
        platform.never()
    }

    /// `SwiftUI.View.submitScope(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "submitScope(_:)"))]
    fn submit_scope(self, platform: Platform, is_blocking: bool) -> SomeView {
        let _ = is_blocking;
        platform.never()
    }

    /// `SwiftUI.View.navigationLinkIndicatorVisibility(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "navigationLinkIndicatorVisibility(_:)", main_actor)
    )]
    fn navigation_link_indicator_visibility(
        self,
        main: MainThread,
        visibility: Visibility,
    ) -> SomeView {
        let _ = visibility;
        main.never()
    }

    /// `SwiftUI.View.navigationBarBackButtonHidden(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "navigationBarBackButtonHidden(_:)")
    )]
    fn navigation_bar_back_button_hidden(
        self,
        platform: Platform,
        hides_back_button: bool,
    ) -> SomeView {
        let _ = hides_back_button;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityRespondsToUserInteraction(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRespondsToUserInteraction(_:isEnabled:)")
    )]
    fn accessibility_responds_to_user_interaction_is_enabled(
        self,
        platform: Platform,
        responds_to_user_interaction: bool,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (responds_to_user_interaction, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityRespondsToUserInteraction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRespondsToUserInteraction(_:)")
    )]
    fn accessibility_responds_to_user_interaction(
        self,
        platform: Platform,
        responds_to_user_interaction: bool,
    ) -> SomeView {
        let _ = responds_to_user_interaction;
        platform.never()
    }

    /// `SwiftUI.View.submitLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "submitLabel(_:)"))]
    fn submit_label(self, platform: Platform, submit_label: &SubmitLabel) -> SomeView {
        let _ = submit_label;
        platform.never()
    }

    /// `SwiftUI.View.projectionEffect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "projectionEffect(_:)"))]
    fn projection_effect(self, platform: Platform, transform: &ProjectionTransform) -> SomeView {
        let _ = transform;
        platform.never()
    }

    /// `SwiftUI.View.persistentSystemOverlays(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "persistentSystemOverlays(_:)")
    )]
    fn persistent_system_overlays(self, platform: Platform, visibility: Visibility) -> SomeView {
        let _ = visibility;
        platform.never()
    }

    /// `SwiftUI.View.windowToolbarFullScreenVisibility(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowToolbarFullScreenVisibility(_:)")
    )]
    fn window_toolbar_full_screen_visibility(
        self,
        platform: Platform,
        visibility: &WindowToolbarFullScreenVisibility,
    ) -> SomeView {
        let _ = visibility;
        platform.never()
    }

    /// `SwiftUI.View.paletteSelectionEffect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "paletteSelectionEffect(_:)"))]
    fn palette_selection_effect(
        self,
        platform: Platform,
        effect: &PaletteSelectionEffect,
    ) -> SomeView {
        let _ = effect;
        platform.never()
    }

    /// `SwiftUI.View.moveDisabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveDisabled(_:)"))]
    fn move_disabled(self, platform: Platform, is_disabled: bool) -> SomeView {
        let _ = is_disabled;
        platform.never()
    }

    /// `SwiftUI.View.scrollContentBackground(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollContentBackground(_:)"))]
    fn scroll_content_background(self, platform: Platform, visibility: Visibility) -> SomeView {
        let _ = visibility;
        platform.never()
    }

    /// `SwiftUI.View.inspectorColumnWidth(min:ideal:max:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "inspectorColumnWidth(min:ideal:max:)",
            measured = "min",
            measured = "max"
        )
    )]
    fn inspector_column_width_min_ideal_max(
        self,
        platform: Platform,
        min: Option<f64>,
        ideal: f64,
        max: Option<f64>,
    ) -> SomeView {
        let _ = (min, ideal, max);
        platform.never()
    }

    /// `SwiftUI.View.inspectorColumnWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inspectorColumnWidth(_:)"))]
    fn inspector_column_width(self, platform: Platform, width: f64) -> SomeView {
        let _ = width;
        platform.never()
    }

    /// `SwiftUI.View.previewDevice(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "previewDevice(_:)"))]
    fn preview_device(self, platform: Platform, value: Option<&PreviewDevice>) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.previewDisplayName(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "previewDisplayName(_:)"))]
    fn preview_display_name(self, platform: Platform, value: Option<&str>) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.previewInterfaceOrientation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "previewInterfaceOrientation(_:)")
    )]
    fn preview_interface_orientation(
        self,
        platform: Platform,
        value: &InterfaceOrientation,
    ) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.defaultScrollAnchor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultScrollAnchor(_:)"))]
    fn default_scroll_anchor(self, platform: Platform, anchor: Option<&UnitPoint>) -> SomeView {
        let _ = anchor;
        platform.never()
    }

    /// `SwiftUI.View.defaultScrollAnchor(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultScrollAnchor(_:for:)"))]
    fn default_scroll_anchor_for(
        self,
        platform: Platform,
        anchor: Option<&UnitPoint>,
        role: &ScrollAnchorRole,
    ) -> SomeView {
        let _ = (anchor, role);
        platform.never()
    }

    /// `SwiftUI.View.backgroundExtensionEffect()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "backgroundExtensionEffect()",
            main_actor,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn background_extension_effect(self, main: MainThread, since: Since26_0) -> SomeView {
        let _ = since;
        main.never()
    }

    /// `SwiftUI.View.backgroundExtensionEffect(isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "backgroundExtensionEffect(isEnabled:)",
            main_actor,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn background_extension_effect_is_enabled(
        self,
        main: MainThread,
        since: Since26_0,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (since, is_enabled);
        main.never()
    }

    /// `SwiftUI.View.scrollIndicators(_:axes:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollIndicators(_:axes:)"))]
    fn scroll_indicators(
        self,
        platform: Platform,
        visibility: &ScrollIndicatorVisibility,
        axes: &AxisSet,
    ) -> SomeView {
        let _ = (visibility, axes);
        platform.never()
    }

    /// `SwiftUI.View.scrollEdgeEffectHidden(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scrollEdgeEffectHidden(_:for:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn scroll_edge_effect_hidden(
        self,
        platform: Platform,
        since: Since26_0,
        hidden: bool,
        edges: &EdgeSet,
    ) -> SomeView {
        let _ = (since, hidden, edges);
        platform.never()
    }

    /// `SwiftUI.View.scrollInputBehavior(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollInputBehavior(_:for:)", main_actor)
    )]
    fn scroll_input_behavior(
        self,
        main: MainThread,
        behavior: &ScrollInputBehavior,
        input: &ScrollInputKind,
    ) -> SomeView {
        let _ = (behavior, input);
        main.never()
    }

    /// `SwiftUI.View.scrollIndicatorsFlash(onAppear:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollIndicatorsFlash(onAppear:)")
    )]
    fn scroll_indicators_flash(self, platform: Platform, on_appear: bool) -> SomeView {
        let _ = on_appear;
        platform.never()
    }

    /// `SwiftUI.View.scrollDisabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollDisabled(_:)"))]
    fn scroll_disabled(self, platform: Platform, disabled: bool) -> SomeView {
        let _ = disabled;
        platform.never()
    }

    /// `SwiftUI.View.scrollClipDisabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollClipDisabled(_:)"))]
    fn scroll_clip_disabled(self, platform: Platform, disabled: bool) -> SomeView {
        let _ = disabled;
        platform.never()
    }

    /// `SwiftUI.View.scrollDismissesKeyboard(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollDismissesKeyboard(_:)"))]
    fn scroll_dismisses_keyboard(
        self,
        platform: Platform,
        mode: &ScrollDismissesKeyboardMode,
    ) -> SomeView {
        let _ = mode;
        platform.never()
    }

    /// `SwiftUI.View.scrollBounceBehavior(_:axes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollBounceBehavior(_:axes:)")
    )]
    fn scroll_bounce_behavior(
        self,
        platform: Platform,
        behavior: &ScrollBounceBehavior,
        axes: &AxisSet,
    ) -> SomeView {
        let _ = (behavior, axes);
        platform.never()
    }

    /// `SwiftUI.View.focusSection()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "focusSection()", available = "macOS 15.0")
    )]
    fn focus_section(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDirectTouch(_:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDirectTouch(_:options:)")
    )]
    fn accessibility_direct_touch(
        self,
        platform: Platform,
        is_direct_touch_area: bool,
        options: &AccessibilityDirectTouchOptions,
    ) -> SomeView {
        let _ = (is_direct_touch_area, options);
        platform.never()
    }

    /// `SwiftUI.View.listItemTint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "listItemTint(_:)"))]
    fn list_item_tint_option_list_item_tint(
        self,
        platform: Platform,
        tint: Option<&ListItemTint>,
    ) -> SomeView {
        let _ = tint;
        platform.never()
    }

    /// `SwiftUI.View.listItemTint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "listItemTint(_:)"))]
    fn list_item_tint_option_color(self, platform: Platform, tint: Option<&Color>) -> SomeView {
        let _ = tint;
        platform.never()
    }

    /// `SwiftUI.View.labelsHidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "labelsHidden()"))]
    fn labels_hidden(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHidden(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHidden(_:isEnabled:)")
    )]
    fn accessibility_hidden_is_enabled(
        self,
        platform: Platform,
        hidden: bool,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (hidden, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityHidden(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHidden(_:)"))]
    fn accessibility_hidden(self, platform: Platform, hidden: bool) -> SomeView {
        let _ = hidden;
        platform.never()
    }

    /// `SwiftUI.View.menuActionDismissBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "menuActionDismissBehavior(_:)")
    )]
    fn menu_action_dismiss_behavior(
        self,
        platform: Platform,
        behavior: &MenuActionDismissBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.textInputCompletion(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textInputCompletion(_:)", available = "macOS 15.0")
    )]
    fn text_input_completion(self, platform: Platform, completion: &str) -> SomeView {
        let _ = completion;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityScrollStatus(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "accessibilityScrollStatus(_:isEnabled:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn accessibility_scroll_status_is_enabled_text(
        self,
        platform: Platform,
        since: Since26_0,
        status: &Text,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (since, status, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityScrollStatus(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "accessibilityScrollStatus(_:isEnabled:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn accessibility_scroll_status_is_enabled_localized_string_key(
        self,
        platform: Platform,
        since: Since26_0,
        status_key: &LocalizedStringKey,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (since, status_key, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityScrollStatus(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "accessibilityScrollStatus(_:isEnabled:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn accessibility_scroll_status_is_enabled_localized_string_resource(
        self,
        platform: Platform,
        since: Since26_0,
        status: &LocalizedStringResource,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (since, status, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityInputLabels(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityInputLabels(_:isEnabled:)")
    )]
    fn accessibility_input_labels_is_enabled_text(
        self,
        platform: Platform,
        input_labels: &[&Text],
        is_enabled: bool,
    ) -> SomeView {
        let _ = (input_labels, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityInputLabels(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityInputLabels(_:isEnabled:)")
    )]
    fn accessibility_input_labels_is_enabled_localized_string_key(
        self,
        platform: Platform,
        input_label_keys: &[&LocalizedStringKey],
        is_enabled: bool,
    ) -> SomeView {
        let _ = (input_label_keys, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityInputLabels(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityInputLabels(_:)")
    )]
    fn accessibility_input_labels_text(
        self,
        platform: Platform,
        input_labels: &[&Text],
    ) -> SomeView {
        let _ = input_labels;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityInputLabels(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityInputLabels(_:)")
    )]
    fn accessibility_input_labels_localized_string_key(
        self,
        platform: Platform,
        input_label_keys: &[&LocalizedStringKey],
    ) -> SomeView {
        let _ = input_label_keys;
        platform.never()
    }

    /// `SwiftUI.View.searchCompletion(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "searchCompletion(_:)"))]
    fn search_completion(self, platform: Platform, completion: &str) -> SomeView {
        let _ = completion;
        platform.never()
    }

    /// `SwiftUI.View.searchSuggestions(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "searchSuggestions(_:for:)"))]
    fn search_suggestions(
        self,
        platform: Platform,
        visibility: Visibility,
        placements: &SearchSuggestionsPlacementSet,
    ) -> SomeView {
        let _ = (visibility, placements);
        platform.never()
    }

    /// `SwiftUI.View.buttonBorderShape(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "buttonBorderShape(_:)"))]
    fn button_border_shape(self, platform: Platform, shape: &ButtonBorderShape) -> SomeView {
        let _ = shape;
        platform.never()
    }

    /// `SwiftUI.View.coordinateSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "coordinateSpace(_:)"))]
    fn coordinate_space(self, platform: Platform, name: &NamedCoordinateSpace) -> SomeView {
        let _ = name;
        platform.never()
    }

    /// `SwiftUI.View.deleteDisabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteDisabled(_:)"))]
    fn delete_disabled(self, platform: Platform, is_disabled: bool) -> SomeView {
        let _ = is_disabled;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityIgnoresInvertColors(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityIgnoresInvertColors(_:)")
    )]
    fn accessibility_ignores_invert_colors(self, platform: Platform, active: bool) -> SomeView {
        let _ = active;
        platform.never()
    }

    /// `SwiftUI.View.dialogSeverity(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dialogSeverity(_:)", available = "macOS 15.0")
    )]
    fn dialog_severity(self, platform: Platform, severity: &DialogSeverity) -> SomeView {
        let _ = severity;
        platform.never()
    }

    /// `SwiftUI.View.navigationDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigationDocument(_:)"))]
    fn navigation_document(self, platform: Platform, url: &Url) -> SomeView {
        let _ = url;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityIdentifier(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityIdentifier(_:isEnabled:)")
    )]
    fn accessibility_identifier_is_enabled(
        self,
        platform: Platform,
        identifier: &str,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (identifier, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityIdentifier(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityIdentifier(_:)"))]
    fn accessibility_identifier(self, platform: Platform, identifier: &str) -> SomeView {
        let _ = identifier;
        platform.never()
    }

    /// `SwiftUI.View.toolbar(removing:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolbar(removing:)"))]
    fn toolbar(
        self,
        platform: Platform,
        default_item_kind: Option<&ToolbarDefaultItemKind>,
    ) -> SomeView {
        let _ = default_item_kind;
        platform.never()
    }

    /// `SwiftUI.View.safeAreaBar(edge:alignment:spacing:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "safeAreaBar(edge:alignment:spacing:content:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0",
            callback = "during",
            measured = "spacing"
        )
    )]
    fn safe_area_bar_edge_alignment_spacing_content_vertical_edge_horizontal_alignment(
        self,
        platform: Platform,
        since: Since26_0,
        edge: VerticalEdge,
        alignment: &HorizontalAlignment,
        spacing: Option<f64>,
        content: Box<dyn FnMut() -> SomeView>,
    ) -> SomeView {
        let _ = (since, edge, alignment, spacing, content);
        platform.never()
    }

    /// `SwiftUI.View.safeAreaBar(edge:alignment:spacing:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "safeAreaBar(edge:alignment:spacing:content:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0",
            callback = "during",
            measured = "spacing"
        )
    )]
    fn safe_area_bar_edge_alignment_spacing_content_horizontal_edge_vertical_alignment(
        self,
        platform: Platform,
        since: Since26_0,
        edge: HorizontalEdge,
        alignment: &VerticalAlignment,
        spacing: Option<f64>,
        content: Box<dyn FnMut() -> SomeView>,
    ) -> SomeView {
        let _ = (since, edge, alignment, spacing, content);
        platform.never()
    }

    /// `SwiftUI.View.prefersDefaultFocus(_:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "prefersDefaultFocus(_:in:)", available = "macOS 15.0")
    )]
    fn prefers_default_focus(
        self,
        platform: Platform,
        prefers_default_focus: bool,
        namespace: &NamespaceId,
    ) -> SomeView {
        let _ = (prefers_default_focus, namespace);
        platform.never()
    }

    /// `SwiftUI.View.focusScope(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "focusScope(_:)", available = "macOS 15.0")
    )]
    fn focus_scope(self, platform: Platform, namespace: &NamespaceId) -> SomeView {
        let _ = namespace;
        platform.never()
    }

    /// `SwiftUI.View.gridCellColumns(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "gridCellColumns(_:)"))]
    fn grid_cell_columns(self, platform: Platform, count: isize) -> SomeView {
        let _ = count;
        platform.never()
    }

    /// `SwiftUI.View.gridCellAnchor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "gridCellAnchor(_:)"))]
    fn grid_cell_anchor(self, platform: Platform, anchor: &UnitPoint) -> SomeView {
        let _ = anchor;
        platform.never()
    }

    /// `SwiftUI.View.gridColumnAlignment(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "gridColumnAlignment(_:)"))]
    fn grid_column_alignment(self, platform: Platform, guide: &HorizontalAlignment) -> SomeView {
        let _ = guide;
        platform.never()
    }

    /// `SwiftUI.View.gridCellUnsizedAxes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "gridCellUnsizedAxes(_:)"))]
    fn grid_cell_unsized_axes(self, platform: Platform, axes: &AxisSet) -> SomeView {
        let _ = axes;
        platform.never()
    }

    /// `SwiftUI.View.navigationTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigationTitle(_:)"))]
    fn navigation_title_text(self, platform: Platform, title: &Text) -> SomeView {
        let _ = title;
        platform.never()
    }

    /// `SwiftUI.View.navigationTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigationTitle(_:)"))]
    fn navigation_title_localized_string_key(
        self,
        platform: Platform,
        title_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = title_key;
        platform.never()
    }

    /// `SwiftUI.View.navigationTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigationTitle(_:)"))]
    fn navigation_title_localized_string_resource(
        self,
        platform: Platform,
        title_resource: &LocalizedStringResource,
    ) -> SomeView {
        let _ = title_resource;
        platform.never()
    }

    /// `SwiftUI.View.assistiveAccessNavigationIcon(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "assistiveAccessNavigationIcon(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn assistive_access_navigation_icon(
        self,
        platform: Platform,
        since: Since26_0,
        icon: &Image,
    ) -> SomeView {
        let _ = (since, icon);
        platform.never()
    }

    /// `SwiftUI.View.assistiveAccessNavigationIcon(systemImage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "assistiveAccessNavigationIcon(systemImage:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn assistive_access_navigation_icon_system_image(
        self,
        platform: Platform,
        since: Since26_0,
        system_image: &str,
    ) -> SomeView {
        let _ = (since, system_image);
        platform.never()
    }

    /// `SwiftUI.View.navigationTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigationTitle(_:)"))]
    fn navigation_title_binding_swift_string(
        self,
        platform: Platform,
        title: &Binding<SwiftString>,
    ) -> SomeView {
        let _ = title;
        platform.never()
    }

    /// `SwiftUI.View.navigationSubtitle(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "navigationSubtitle(_:)",
            available = "macOS 15.0, iOS 26.0, macCatalyst 18.0"
        )
    )]
    fn navigation_subtitle_text(
        self,
        platform: Platform,
        since: SinceMacos15_0Ios26_0Catalyst18_0,
        subtitle: &Text,
    ) -> SomeView {
        let _ = (since, subtitle);
        platform.never()
    }

    /// `SwiftUI.View.navigationSubtitle(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "navigationSubtitle(_:)",
            available = "macOS 15.0, iOS 26.0, macCatalyst 18.0"
        )
    )]
    fn navigation_subtitle_localized_string_key(
        self,
        platform: Platform,
        since: SinceMacos15_0Ios26_0Catalyst18_0,
        subtitle_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = (since, subtitle_key);
        platform.never()
    }

    /// `SwiftUI.View.navigationSubtitle(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "navigationSubtitle(_:)",
            available = "macOS 15.0, iOS 26.0, macCatalyst 18.0"
        )
    )]
    fn navigation_subtitle_localized_string_resource(
        self,
        platform: Platform,
        since: SinceMacos15_0Ios26_0Catalyst18_0,
        subtitle_key: &LocalizedStringResource,
    ) -> SomeView {
        let _ = (since, subtitle_key);
        platform.never()
    }

    /// `SwiftUI.View.hidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hidden()"))]
    fn hidden(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.touchBarItemPrincipal(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "touchBarItemPrincipal(_:)", available = "macOS 15.0")
    )]
    fn touch_bar_item_principal(self, platform: Platform, principal: bool) -> SomeView {
        let _ = principal;
        platform.never()
    }

    /// `SwiftUI.View.touchBarCustomizationLabel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "touchBarCustomizationLabel(_:)", available = "macOS 15.0")
    )]
    fn touch_bar_customization_label(self, platform: Platform, label: &Text) -> SomeView {
        let _ = label;
        platform.never()
    }

    /// `SwiftUI.View.searchPresentationToolbarBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchPresentationToolbarBehavior(_:)")
    )]
    fn search_presentation_toolbar_behavior(
        self,
        platform: Platform,
        behavior: &SearchPresentationToolbarBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.textSelectionAffinity(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textSelectionAffinity(_:)"))]
    fn text_selection_affinity(
        self,
        platform: Platform,
        affinity: TextSelectionAffinity,
    ) -> SomeView {
        let _ = affinity;
        platform.never()
    }

    /// `SwiftUI.View.menuIndicator(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menuIndicator(_:)"))]
    fn menu_indicator(self, platform: Platform, visibility: Visibility) -> SomeView {
        let _ = visibility;
        platform.never()
    }

    /// `SwiftUI.View.tableColumnHeaders(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableColumnHeaders(_:)"))]
    fn table_column_headers(self, platform: Platform, visibility: Visibility) -> SomeView {
        let _ = visibility;
        platform.never()
    }

    /// `SwiftUI.View.toolbarTitleDisplayMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolbarTitleDisplayMode(_:)"))]
    fn toolbar_title_display_mode(
        self,
        platform: Platform,
        mode: &ToolbarTitleDisplayMode,
    ) -> SomeView {
        let _ = mode;
        platform.never()
    }

    /// `SwiftUI.View.badge(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "badge(_:)"))]
    fn badge_isize(self, platform: Platform, count: isize) -> SomeView {
        let _ = count;
        platform.never()
    }

    /// `SwiftUI.View.badge(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "badge(_:)"))]
    fn badge_option_text(self, platform: Platform, label: Option<&Text>) -> SomeView {
        let _ = label;
        platform.never()
    }

    /// `SwiftUI.View.badge(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "badge(_:)"))]
    fn badge_option_localized_string_key(
        self,
        platform: Platform,
        key: Option<&LocalizedStringKey>,
    ) -> SomeView {
        let _ = key;
        platform.never()
    }

    /// `SwiftUI.View.badge(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "badge(_:)"))]
    fn badge_option_localized_string_resource(
        self,
        platform: Platform,
        resource: Option<&LocalizedStringResource>,
    ) -> SomeView {
        let _ = resource;
        platform.never()
    }

    /// `SwiftUI.View.keyboardShortcut(_:modifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "keyboardShortcut(_:modifiers:)")
    )]
    fn keyboard_shortcut_modifiers(
        self,
        platform: Platform,
        key: &KeyEquivalent,
        modifiers: &EventModifiers,
    ) -> SomeView {
        let _ = (key, modifiers);
        platform.never()
    }

    /// `SwiftUI.View.keyboardShortcut(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyboardShortcut(_:)"))]
    fn keyboard_shortcut_keyboard_shortcut(
        self,
        platform: Platform,
        shortcut: &KeyboardShortcut,
    ) -> SomeView {
        let _ = shortcut;
        platform.never()
    }

    /// `SwiftUI.View.keyboardShortcut(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyboardShortcut(_:)"))]
    fn keyboard_shortcut_option_keyboard_shortcut(
        self,
        platform: Platform,
        shortcut: Option<&KeyboardShortcut>,
    ) -> SomeView {
        let _ = shortcut;
        platform.never()
    }

    /// `SwiftUI.View.keyboardShortcut(_:modifiers:localization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "keyboardShortcut(_:modifiers:localization:)")
    )]
    fn keyboard_shortcut_modifiers_localization(
        self,
        platform: Platform,
        key: &KeyEquivalent,
        modifiers: &EventModifiers,
        localization: &KeyboardShortcutLocalization,
    ) -> SomeView {
        let _ = (key, modifiers, localization);
        platform.never()
    }

    /// `SwiftUI.View.autocorrectionDisabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "autocorrectionDisabled(_:)"))]
    fn autocorrection_disabled(self, platform: Platform, disable: bool) -> SomeView {
        let _ = disable;
        platform.never()
    }

    /// `SwiftUI.View.pointerStyle(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "pointerStyle(_:)", available = "macOS 15.0")
    )]
    fn pointer_style(self, platform: Platform, style: Option<&PointerStyle>) -> SomeView {
        let _ = style;
        platform.never()
    }

    /// `SwiftUI.View.presentationDragIndicator(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationDragIndicator(_:)")
    )]
    fn presentation_drag_indicator(self, platform: Platform, visibility: Visibility) -> SomeView {
        let _ = visibility;
        platform.never()
    }

    /// `SwiftUI.View.presentationBackgroundInteraction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationBackgroundInteraction(_:)")
    )]
    fn presentation_background_interaction(
        self,
        platform: Platform,
        interaction: &PresentationBackgroundInteraction,
    ) -> SomeView {
        let _ = interaction;
        platform.never()
    }

    /// `SwiftUI.View.presentationCompactAdaptation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationCompactAdaptation(_:)")
    )]
    fn presentation_compact_adaptation(
        self,
        platform: Platform,
        adaptation: &PresentationAdaptation,
    ) -> SomeView {
        let _ = adaptation;
        platform.never()
    }

    /// `SwiftUI.View.presentationCompactAdaptation(horizontal:vertical:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationCompactAdaptation(horizontal:vertical:)")
    )]
    fn presentation_compact_adaptation_horizontal_vertical(
        self,
        platform: Platform,
        horizontal_adaptation: &PresentationAdaptation,
        vertical_adaptation: &PresentationAdaptation,
    ) -> SomeView {
        let _ = (horizontal_adaptation, vertical_adaptation);
        platform.never()
    }

    /// `SwiftUI.View.presentationContentInteraction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationContentInteraction(_:)")
    )]
    fn presentation_content_interaction(
        self,
        platform: Platform,
        behavior: &PresentationContentInteraction,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.buttonRepeatBehavior(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "buttonRepeatBehavior(_:)"))]
    fn button_repeat_behavior(
        self,
        platform: Platform,
        behavior: &ButtonRepeatBehavior,
    ) -> SomeView {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.View.scrollPosition(_:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollPosition(_:anchor:)"))]
    fn scroll_position(
        self,
        platform: Platform,
        position: &Binding<ScrollPosition>,
        anchor: Option<&UnitPoint>,
    ) -> SomeView {
        let _ = (position, anchor);
        platform.never()
    }

    /// `SwiftUI.View.tabViewCustomization(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabViewCustomization(_:)"))]
    fn tab_view_customization(
        self,
        platform: Platform,
        customization: Option<&Binding<TabViewCustomization>>,
    ) -> SomeView {
        let _ = customization;
        platform.never()
    }

    /// `SwiftUI.View.focusable(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "focusable(_:)"))]
    fn focusable(self, platform: Platform, is_focusable: bool) -> SomeView {
        let _ = is_focusable;
        platform.never()
    }

    /// `SwiftUI.View.focusable(_:interactions:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "focusable(_:interactions:)"))]
    fn focusable_interactions(
        self,
        platform: Platform,
        is_focusable: bool,
        interactions: &FocusInteractions,
    ) -> SomeView {
        let _ = (is_focusable, interactions);
        platform.never()
    }

    /// `SwiftUI.View.focusEffectDisabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "focusEffectDisabled(_:)"))]
    fn focus_effect_disabled(self, platform: Platform, disabled: bool) -> SomeView {
        let _ = disabled;
        platform.never()
    }

    /// `SwiftUI.View.labelsVisibility(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "labelsVisibility(_:)"))]
    fn labels_visibility(self, platform: Platform, visibility: Visibility) -> SomeView {
        let _ = visibility;
        platform.never()
    }

    /// `SwiftUI.View.toolbarRole(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolbarRole(_:)"))]
    fn toolbar_role(self, platform: Platform, role: &ToolbarRole) -> SomeView {
        let _ = role;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityAddTraits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityAddTraits(_:)"))]
    fn accessibility_add_traits(
        self,
        platform: Platform,
        traits: &AccessibilityTraits,
    ) -> SomeView {
        let _ = traits;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityRemoveTraits(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRemoveTraits(_:)")
    )]
    fn accessibility_remove_traits(
        self,
        platform: Platform,
        traits: &AccessibilityTraits,
    ) -> SomeView {
        let _ = traits;
        platform.never()
    }

    /// `SwiftUI.View.interactiveDismissDisabled(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interactiveDismissDisabled(_:)")
    )]
    fn interactive_dismiss_disabled(self, platform: Platform, is_disabled: bool) -> SomeView {
        let _ = is_disabled;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityElement(children:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityElement(children:)")
    )]
    fn accessibility_element(
        self,
        platform: Platform,
        children: &AccessibilityChildBehavior,
    ) -> SomeView {
        let _ = children;
        platform.never()
    }

    /// `SwiftUI.View.interactionActivityTrackingTag(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interactionActivityTrackingTag(_:)")
    )]
    fn interaction_activity_tracking_tag(self, platform: Platform, tag: &str) -> SomeView {
        let _ = tag;
        platform.never()
    }

    /// `SwiftUI.View.labelReservedIconWidth(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "labelReservedIconWidth(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn label_reserved_icon_width(
        self,
        platform: Platform,
        since: Since26_0,
        value: f64,
    ) -> SomeView {
        let _ = (since, value);
        platform.never()
    }

    /// `SwiftUI.View.labelIconToTitleSpacing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "labelIconToTitleSpacing(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn label_icon_to_title_spacing(
        self,
        platform: Platform,
        since: Since26_0,
        value: f64,
    ) -> SomeView {
        let _ = (since, value);
        platform.never()
    }

    /// `SwiftUI.View.badgeProminence(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "badgeProminence(_:)"))]
    fn badge_prominence(self, platform: Platform, prominence: &BadgeProminence) -> SomeView {
        let _ = prominence;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityActivationPoint(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityActivationPoint(_:isEnabled:)")
    )]
    fn accessibility_activation_point_is_enabled_cg_point(
        self,
        platform: Platform,
        activation_point: CgPoint,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (activation_point, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityActivationPoint(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityActivationPoint(_:isEnabled:)")
    )]
    fn accessibility_activation_point_is_enabled_unit_point(
        self,
        platform: Platform,
        activation_point: &UnitPoint,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (activation_point, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDragPoint(_:description:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDragPoint(_:description:isEnabled:)")
    )]
    fn accessibility_drag_point_description_is_enabled_text(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &Text,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (point, description, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDragPoint(_:description:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDragPoint(_:description:isEnabled:)")
    )]
    fn accessibility_drag_point_description_is_enabled_localized_string_key(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &LocalizedStringKey,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (point, description, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDragPoint(_:description:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDragPoint(_:description:isEnabled:)")
    )]
    fn accessibility_drag_point_description_is_enabled_localized_string_resource(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &LocalizedStringResource,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (point, description, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDropPoint(_:description:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDropPoint(_:description:isEnabled:)")
    )]
    fn accessibility_drop_point_description_is_enabled_text(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &Text,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (point, description, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDropPoint(_:description:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDropPoint(_:description:isEnabled:)")
    )]
    fn accessibility_drop_point_description_is_enabled_localized_string_key(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &LocalizedStringKey,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (point, description, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDropPoint(_:description:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDropPoint(_:description:isEnabled:)")
    )]
    fn accessibility_drop_point_description_is_enabled_localized_string_resource(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &LocalizedStringResource,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (point, description, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityActivationPoint(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityActivationPoint(_:)")
    )]
    fn accessibility_activation_point_cg_point(
        self,
        platform: Platform,
        activation_point: CgPoint,
    ) -> SomeView {
        let _ = activation_point;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityActivationPoint(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityActivationPoint(_:)")
    )]
    fn accessibility_activation_point_unit_point(
        self,
        platform: Platform,
        activation_point: &UnitPoint,
    ) -> SomeView {
        let _ = activation_point;
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDragPoint(_:description:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDragPoint(_:description:)")
    )]
    fn accessibility_drag_point_description_text(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &Text,
    ) -> SomeView {
        let _ = (point, description);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDragPoint(_:description:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDragPoint(_:description:)")
    )]
    fn accessibility_drag_point_description_localized_string_key(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &LocalizedStringKey,
    ) -> SomeView {
        let _ = (point, description);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDragPoint(_:description:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDragPoint(_:description:)")
    )]
    fn accessibility_drag_point_description_localized_string_resource(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &LocalizedStringResource,
    ) -> SomeView {
        let _ = (point, description);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDropPoint(_:description:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDropPoint(_:description:)")
    )]
    fn accessibility_drop_point_description_text(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &Text,
    ) -> SomeView {
        let _ = (point, description);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDropPoint(_:description:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDropPoint(_:description:)")
    )]
    fn accessibility_drop_point_description_localized_string_key(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &LocalizedStringKey,
    ) -> SomeView {
        let _ = (point, description);
        platform.never()
    }

    /// `SwiftUI.View.accessibilityDropPoint(_:description:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDropPoint(_:description:)")
    )]
    fn accessibility_drop_point_description_localized_string_resource(
        self,
        platform: Platform,
        point: &UnitPoint,
        description: &LocalizedStringResource,
    ) -> SomeView {
        let _ = (point, description);
        platform.never()
    }

    /// `SwiftUI.View.help(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "help(_:)"))]
    fn help_localized_string_key(
        self,
        platform: Platform,
        text_key: &LocalizedStringKey,
    ) -> SomeView {
        let _ = text_key;
        platform.never()
    }

    /// `SwiftUI.View.help(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "help(_:)"))]
    fn help_localized_string_resource(
        self,
        platform: Platform,
        text_key: &LocalizedStringResource,
    ) -> SomeView {
        let _ = text_key;
        platform.never()
    }

    /// `SwiftUI.View.help(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "help(_:)"))]
    fn help_text(self, platform: Platform, text: &Text) -> SomeView {
        let _ = text;
        platform.never()
    }

    /// `SwiftUI.View.disabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "disabled(_:)"))]
    fn disabled(self, platform: Platform, disabled: bool) -> SomeView {
        let _ = disabled;
        platform.never()
    }

    /// `SwiftUI.View.offset(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offset(_:)"))]
    fn offset(self, platform: Platform, offset: CgSize) -> SomeView {
        let _ = offset;
        platform.never()
    }

    /// `SwiftUI.View.offset(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offset(x:y:)"))]
    fn offset_x_y(self, platform: Platform, x: f64, y: f64) -> SomeView {
        let _ = (x, y);
        platform.never()
    }

    /// `SwiftUI.View.fixedSize(horizontal:vertical:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fixedSize(horizontal:vertical:)")
    )]
    fn fixed_size_horizontal_vertical(
        self,
        platform: Platform,
        horizontal: bool,
        vertical: bool,
    ) -> SomeView {
        let _ = (horizontal, vertical);
        platform.never()
    }

    /// `SwiftUI.View.fixedSize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fixedSize()"))]
    fn fixed_size(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.rotationEffect(_:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rotationEffect(_:anchor:)"))]
    fn rotation_effect(self, platform: Platform, angle: &Angle, anchor: &UnitPoint) -> SomeView {
        let _ = (angle, anchor);
        platform.never()
    }

    /// `SwiftUI.View.padding(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "padding(_:)"))]
    fn padding_edge_insets(self, platform: Platform, insets: &EdgeInsets) -> SomeView {
        let _ = insets;
        platform.never()
    }

    /// `SwiftUI.View.padding(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "padding(_:)"))]
    fn padding_f64(self, platform: Platform, length: f64) -> SomeView {
        let _ = length;
        platform.never()
    }

    /// `SwiftUI.View.blendMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "blendMode(_:)"))]
    fn blend_mode(self, platform: Platform, blend_mode: BlendMode) -> SomeView {
        let _ = blend_mode;
        platform.never()
    }

    /// `SwiftUI.View.privacySensitive(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "privacySensitive(_:)"))]
    fn privacy_sensitive(self, platform: Platform, sensitive: bool) -> SomeView {
        let _ = sensitive;
        platform.never()
    }

    /// `SwiftUI.View.contrast(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contrast(_:)"))]
    fn contrast(self, platform: Platform, amount: f64) -> SomeView {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.View.onOpenURL(prefersInApp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "onOpenURL(prefersInApp:)",
            main_actor,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn on_open_url(self, main: MainThread, since: Since26_0, prefers_in_app: bool) -> SomeView {
        let _ = (since, prefers_in_app);
        main.never()
    }

    /// `SwiftUI.View.blur(radius:opaque:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "blur(radius:opaque:)"))]
    fn blur(self, platform: Platform, radius: f64, opaque: bool) -> SomeView {
        let _ = (radius, opaque);
        platform.never()
    }

    /// `SwiftUI.View.colorInvert()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "colorInvert()"))]
    fn color_invert(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.grayscale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "grayscale(_:)"))]
    fn grayscale(self, platform: Platform, amount: f64) -> SomeView {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.View.opacity(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "opacity(_:)"))]
    fn opacity(self, platform: Platform, opacity: f64) -> SomeView {
        let _ = opacity;
        platform.never()
    }

    /// `SwiftUI.View.shadow(color:radius:x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shadow(color:radius:x:y:)"))]
    fn shadow(self, platform: Platform, color: &Color, radius: f64, x: f64, y: f64) -> SomeView {
        let _ = (color, radius, x, y);
        platform.never()
    }

    /// `SwiftUI.View.drawingGroup(opaque:colorMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawingGroup(opaque:colorMode:)")
    )]
    fn drawing_group(
        self,
        platform: Platform,
        opaque: bool,
        color_mode: ColorRenderingMode,
    ) -> SomeView {
        let _ = (opaque, color_mode);
        platform.never()
    }

    /// `SwiftUI.View.brightness(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "brightness(_:)"))]
    fn brightness(self, platform: Platform, amount: f64) -> SomeView {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.View.geometryGroup()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "geometryGroup()"))]
    fn geometry_group(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.compositingGroup()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compositingGroup()"))]
    fn compositing_group(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.position(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "position(_:)"))]
    fn position(self, platform: Platform, position: CgPoint) -> SomeView {
        let _ = position;
        platform.never()
    }

    /// `SwiftUI.View.position(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "position(x:y:)"))]
    fn position_x_y(self, platform: Platform, x: f64, y: f64) -> SomeView {
        let _ = (x, y);
        platform.never()
    }

    /// `SwiftUI.View.underline(_:pattern:color:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "underline(_:pattern:color:)"))]
    fn underline(
        self,
        platform: Platform,
        is_active: bool,
        pattern: &TextLineStylePattern,
        color: Option<&Color>,
    ) -> SomeView {
        let _ = (is_active, pattern, color);
        platform.never()
    }

    /// `SwiftUI.View.strikethrough(_:pattern:color:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "strikethrough(_:pattern:color:)")
    )]
    fn strikethrough(
        self,
        platform: Platform,
        is_active: bool,
        pattern: &TextLineStylePattern,
        color: Option<&Color>,
    ) -> SomeView {
        let _ = (is_active, pattern, color);
        platform.never()
    }

    /// `SwiftUI.View.redacted(reason:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "redacted(reason:)"))]
    fn redacted(self, platform: Platform, reason: &RedactionReasons) -> SomeView {
        let _ = reason;
        platform.never()
    }

    /// `SwiftUI.View.unredacted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unredacted()"))]
    fn unredacted(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.controlSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "controlSize(_:)"))]
    fn control_size(self, platform: Platform, control_size: ControlSize) -> SomeView {
        let _ = control_size;
        platform.never()
    }

    /// `SwiftUI.View.materialActiveAppearance(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "materialActiveAppearance(_:)")
    )]
    fn material_active_appearance(
        self,
        platform: Platform,
        appearance: &MaterialActiveAppearance,
    ) -> SomeView {
        let _ = appearance;
        platform.never()
    }

    /// `SwiftUI.View.transformEffect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "transformEffect(_:)"))]
    fn transform_effect(self, platform: Platform, transform: CgAffineTransform) -> SomeView {
        let _ = transform;
        platform.never()
    }

    /// `SwiftUI.View.symbolRenderingMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symbolRenderingMode(_:)"))]
    fn symbol_rendering_mode(
        self,
        platform: Platform,
        mode: Option<&SymbolRenderingMode>,
    ) -> SomeView {
        let _ = mode;
        platform.never()
    }

    /// `SwiftUI.View.colorEffect(_:isEnabled:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "colorEffect(_:isEnabled:)"))]
    fn color_effect(self, platform: Platform, shader: &Shader, is_enabled: bool) -> SomeView {
        let _ = (shader, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.distortionEffect(_:maxSampleOffset:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "distortionEffect(_:maxSampleOffset:isEnabled:)")
    )]
    fn distortion_effect(
        self,
        platform: Platform,
        shader: &Shader,
        max_sample_offset: CgSize,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (shader, max_sample_offset, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.layerEffect(_:maxSampleOffset:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layerEffect(_:maxSampleOffset:isEnabled:)")
    )]
    fn layer_effect(
        self,
        platform: Platform,
        shader: &Shader,
        max_sample_offset: CgSize,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (shader, max_sample_offset, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.aspectRatio(_:contentMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "aspectRatio(_:contentMode:)"))]
    fn aspect_ratio(
        self,
        platform: Platform,
        aspect_ratio: CgSize,
        content_mode: ContentMode,
    ) -> SomeView {
        let _ = (aspect_ratio, content_mode);
        platform.never()
    }

    /// `SwiftUI.View.scaledToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaledToFit()"))]
    fn scaled_to_fit(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.scaledToFill()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaledToFill()"))]
    fn scaled_to_fill(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.zIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "zIndex(_:)"))]
    fn z_index(self, platform: Platform, value: f64) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.multilineTextAlignment(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "multilineTextAlignment(_:)"))]
    fn multiline_text_alignment(self, platform: Platform, alignment: TextAlignment) -> SomeView {
        let _ = alignment;
        platform.never()
    }

    /// `SwiftUI.View.truncationMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "truncationMode(_:)"))]
    fn truncation_mode(self, platform: Platform, mode: TextTruncationMode) -> SomeView {
        let _ = mode;
        platform.never()
    }

    /// `SwiftUI.View.lineSpacing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lineSpacing(_:)"))]
    fn line_spacing(self, platform: Platform, line_spacing: f64) -> SomeView {
        let _ = line_spacing;
        platform.never()
    }

    /// `SwiftUI.View.allowsTightening(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowsTightening(_:)"))]
    fn allows_tightening(self, platform: Platform, flag: bool) -> SomeView {
        let _ = flag;
        platform.never()
    }

    /// `SwiftUI.View.minimumScaleFactor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "minimumScaleFactor(_:)"))]
    fn minimum_scale_factor(self, platform: Platform, factor: f64) -> SomeView {
        let _ = factor;
        platform.never()
    }

    /// `SwiftUI.View.textCase(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textCase(_:)"))]
    fn text_case(self, platform: Platform, text_case: Option<TextCase>) -> SomeView {
        let _ = text_case;
        platform.never()
    }

    /// `SwiftUI.View.typesettingLanguage(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "typesettingLanguage(_:isEnabled:)")
    )]
    fn typesetting_language_is_enabled_locale_language(
        self,
        platform: Platform,
        language: &LocaleLanguage,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (language, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.typesettingLanguage(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "typesettingLanguage(_:isEnabled:)")
    )]
    fn typesetting_language_is_enabled_typesetting_language(
        self,
        platform: Platform,
        language: &TypesettingLanguage,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (language, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.lineLimit(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lineLimit(_:)"))]
    fn line_limit(self, platform: Platform, number: Option<isize>) -> SomeView {
        let _ = number;
        platform.never()
    }

    /// `SwiftUI.View.lineLimit(_:reservesSpace:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lineLimit(_:reservesSpace:)"))]
    fn line_limit_reserves_space(
        self,
        platform: Platform,
        limit: isize,
        reserves_space: bool,
    ) -> SomeView {
        let _ = (limit, reserves_space);
        platform.never()
    }

    /// `SwiftUI.View.luminanceToAlpha()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "luminanceToAlpha()"))]
    fn luminance_to_alpha(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.dynamicTypeSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dynamicTypeSize(_:)"))]
    fn dynamic_type_size(self, platform: Platform, size: DynamicTypeSize) -> SomeView {
        let _ = size;
        platform.never()
    }

    /// `SwiftUI.View.frame(width:height:alignment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "frame(width:height:alignment:)",
            measured = "width",
            measured = "height"
        )
    )]
    fn frame(
        self,
        platform: Platform,
        width: Option<f64>,
        height: Option<f64>,
        alignment: &Alignment,
    ) -> SomeView {
        let _ = (width, height, alignment);
        platform.never()
    }

    /// `SwiftUI.View.textScale(_:isEnabled:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textScale(_:isEnabled:)"))]
    fn text_scale(self, platform: Platform, scale: &TextScale, is_enabled: bool) -> SomeView {
        let _ = (scale, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.layoutPriority(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutPriority(_:)"))]
    fn layout_priority(self, platform: Platform, value: f64) -> SomeView {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.View.headerProminence(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "headerProminence(_:)"))]
    fn header_prominence(self, platform: Platform, prominence: Prominence) -> SomeView {
        let _ = prominence;
        platform.never()
    }

    /// `SwiftUI.View.allowedDynamicRange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowedDynamicRange(_:)"))]
    fn allowed_dynamic_range(
        self,
        platform: Platform,
        range: Option<&ImageDynamicRange>,
    ) -> SomeView {
        let _ = range;
        platform.never()
    }

    /// `SwiftUI.View.symbolVariant(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symbolVariant(_:)"))]
    fn symbol_variant(self, platform: Platform, variant: &SymbolVariants) -> SomeView {
        let _ = variant;
        platform.never()
    }

    /// `SwiftUI.View.background(ignoresSafeAreaEdges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "background(ignoresSafeAreaEdges:)")
    )]
    fn background(self, platform: Platform, edges: &EdgeSet) -> SomeView {
        let _ = edges;
        platform.never()
    }

    /// `SwiftUI.View.contentTransition(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contentTransition(_:)"))]
    fn content_transition(self, platform: Platform, transition: &ContentTransition) -> SomeView {
        let _ = transition;
        platform.never()
    }

    /// `SwiftUI.View.saturation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "saturation(_:)"))]
    fn saturation(self, platform: Platform, amount: f64) -> SomeView {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.View.ignoresSafeArea(_:edges:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignoresSafeArea(_:edges:)"))]
    fn ignores_safe_area(
        self,
        platform: Platform,
        regions: &SafeAreaRegions,
        edges: &EdgeSet,
    ) -> SomeView {
        let _ = (regions, edges);
        platform.never()
    }

    /// `SwiftUI.View.allowsHitTesting(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowsHitTesting(_:)"))]
    fn allows_hit_testing(self, platform: Platform, enabled: bool) -> SomeView {
        let _ = enabled;
        platform.never()
    }

    /// `SwiftUI.View.imageScale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "imageScale(_:)"))]
    fn image_scale(self, platform: Platform, scale: ImageScale) -> SomeView {
        let _ = scale;
        platform.never()
    }

    /// `SwiftUI.View.font(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "font(_:)"))]
    fn font(self, platform: Platform, font: Option<&Font>) -> SomeView {
        let _ = font;
        platform.never()
    }

    /// `SwiftUI.View.monospacedDigit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospacedDigit()"))]
    fn monospaced_digit(self, platform: Platform) -> SomeView {
        platform.never()
    }

    /// `SwiftUI.View.monospaced(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospaced(_:)"))]
    fn monospaced(self, platform: Platform, is_active: bool) -> SomeView {
        let _ = is_active;
        platform.never()
    }

    /// `SwiftUI.View.fontWeight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontWeight(_:)"))]
    fn font_weight(self, platform: Platform, weight: Option<&FontWeight>) -> SomeView {
        let _ = weight;
        platform.never()
    }

    /// `SwiftUI.View.fontWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontWidth(_:)"))]
    fn font_width(self, platform: Platform, width: Option<&FontWidth>) -> SomeView {
        let _ = width;
        platform.never()
    }

    /// `SwiftUI.View.bold(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bold(_:)"))]
    fn bold(self, platform: Platform, is_active: bool) -> SomeView {
        let _ = is_active;
        platform.never()
    }

    /// `SwiftUI.View.italic(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "italic(_:)"))]
    fn italic(self, platform: Platform, is_active: bool) -> SomeView {
        let _ = is_active;
        platform.never()
    }

    /// `SwiftUI.View.fontDesign(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fontDesign(_:)"))]
    fn font_design(self, platform: Platform, design: Option<FontDesign>) -> SomeView {
        let _ = design;
        platform.never()
    }

    /// `SwiftUI.View.kerning(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "kerning(_:)"))]
    fn kerning(self, platform: Platform, kerning: f64) -> SomeView {
        let _ = kerning;
        platform.never()
    }

    /// `SwiftUI.View.tracking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tracking(_:)"))]
    fn tracking(self, platform: Platform, tracking: f64) -> SomeView {
        let _ = tracking;
        platform.never()
    }

    /// `SwiftUI.View.baselineOffset(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "baselineOffset(_:)"))]
    fn baseline_offset(self, platform: Platform, baseline_offset: f64) -> SomeView {
        let _ = baseline_offset;
        platform.never()
    }

    /// `SwiftUI.View.containerCornerOffset(_:sizeToFit:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "containerCornerOffset(_:sizeToFit:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn container_corner_offset(
        self,
        platform: Platform,
        since: Since26_0,
        edges: &EdgeSet,
        size_to_fit: bool,
    ) -> SomeView {
        let _ = (since, edges, size_to_fit);
        platform.never()
    }

    /// `SwiftUI.View.colorMultiply(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "colorMultiply(_:)"))]
    fn color_multiply(self, platform: Platform, color: &Color) -> SomeView {
        let _ = color;
        platform.never()
    }

    /// `SwiftUI.View.clipped(antialiased:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clipped(antialiased:)"))]
    fn clipped(self, platform: Platform, antialiased: bool) -> SomeView {
        let _ = antialiased;
        platform.never()
    }

    /// `SwiftUI.View.preferredColorScheme(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "preferredColorScheme(_:)"))]
    fn preferred_color_scheme(
        self,
        platform: Platform,
        color_scheme: Option<ColorScheme>,
    ) -> SomeView {
        let _ = color_scheme;
        platform.never()
    }

    /// `SwiftUI.View.scaleEffect(_:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaleEffect(_:anchor:)"))]
    fn scale_effect_anchor_cg_size(
        self,
        platform: Platform,
        scale: CgSize,
        anchor: &UnitPoint,
    ) -> SomeView {
        let _ = (scale, anchor);
        platform.never()
    }

    /// `SwiftUI.View.scaleEffect(_:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaleEffect(_:anchor:)"))]
    fn scale_effect_anchor_f64(self, platform: Platform, s: f64, anchor: &UnitPoint) -> SomeView {
        let _ = (s, anchor);
        platform.never()
    }

    /// `SwiftUI.View.scaleEffect(x:y:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaleEffect(x:y:anchor:)"))]
    fn scale_effect_x_y_anchor(
        self,
        platform: Platform,
        x: f64,
        y: f64,
        anchor: &UnitPoint,
    ) -> SomeView {
        let _ = (x, y, anchor);
        platform.never()
    }

    /// `SwiftUI.View.safeAreaPadding(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "safeAreaPadding(_:)"))]
    fn safe_area_padding_edge_insets(self, platform: Platform, insets: &EdgeInsets) -> SomeView {
        let _ = insets;
        platform.never()
    }

    /// `SwiftUI.View.safeAreaPadding(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "safeAreaPadding(_:)"))]
    fn safe_area_padding_f64(self, platform: Platform, length: f64) -> SomeView {
        let _ = length;
        platform.never()
    }

    /// `SwiftUI.View.tint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tint(_:)"))]
    fn tint(self, platform: Platform, tint: Option<&Color>) -> SomeView {
        let _ = tint;
        platform.never()
    }

    /// `SwiftUI.View.hueRotation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hueRotation(_:)"))]
    fn hue_rotation(self, platform: Platform, angle: &Angle) -> SomeView {
        let _ = angle;
        platform.never()
    }

    /// `SwiftUI.View.transition(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "transition(_:)"))]
    fn transition(self, platform: Platform, t: &AnyTransition) -> SomeView {
        let _ = t;
        platform.never()
    }

    /// `SwiftUI.View.statusBarHidden(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "statusBarHidden(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn status_bar_hidden(self, platform: Platform, hidden: bool) -> SomeView {
        let _ = hidden;
        platform.never()
    }

    /// `SwiftUI.View.textInputAutocapitalization(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "textInputAutocapitalization(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn text_input_autocapitalization(
        self,
        platform: Platform,
        autocapitalization: Option<&TextInputAutocapitalization>,
    ) -> SomeView {
        let _ = autocapitalization;
        platform.never()
    }

    /// `SwiftUI.View.listSectionIndexVisibility(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "listSectionIndexVisibility(_:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    fn list_section_index_visibility(
        self,
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
        visibility: Visibility,
    ) -> SomeView {
        let _ = (since, visibility);
        platform.never()
    }

    /// `SwiftUI.View.hoverEffect(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hoverEffect(_:)", available = "iOS 18.0, macCatalyst 18.0")
    )]
    fn hover_effect(self, platform: Platform, effect: &HoverEffect) -> SomeView {
        let _ = effect;
        platform.never()
    }

    /// `SwiftUI.View.hoverEffect(_:isEnabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "hoverEffect(_:isEnabled:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn hover_effect_is_enabled(
        self,
        platform: Platform,
        effect: &HoverEffect,
        is_enabled: bool,
    ) -> SomeView {
        let _ = (effect, is_enabled);
        platform.never()
    }

    /// `SwiftUI.View.defaultHoverEffect(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "defaultHoverEffect(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn default_hover_effect(self, platform: Platform, effect: Option<&HoverEffect>) -> SomeView {
        let _ = effect;
        platform.never()
    }

    /// `SwiftUI.View.hoverEffectDisabled(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "hoverEffectDisabled(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn hover_effect_disabled(self, platform: Platform, disabled: bool) -> SomeView {
        let _ = disabled;
        platform.never()
    }

    /// `SwiftUI.View.listSectionSpacing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "listSectionSpacing(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn list_section_spacing_list_section_spacing(
        self,
        platform: Platform,
        spacing: &ListSectionSpacing,
    ) -> SomeView {
        let _ = spacing;
        platform.never()
    }

    /// `SwiftUI.View.listSectionSpacing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "listSectionSpacing(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn list_section_spacing_f64(self, platform: Platform, spacing: f64) -> SomeView {
        let _ = spacing;
        platform.never()
    }

    /// `SwiftUI.View.documentBrowserContextMenu(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "documentBrowserContextMenu(_:)",
            main_actor,
            available = "iOS 18.1, macCatalyst 18.1",
            callback = "main"
        )
    )]
    fn document_browser_context_menu(
        self,
        main: MainThread,
        since: SinceIos18_1Catalyst18_1,
        menu: Box<dyn FnMut(Option<Vec<Url>>) -> SomeView>,
    ) -> SomeView {
        let _ = (since, menu);
        main.never()
    }

    /// `SwiftUI.View.defersSystemGestures(on:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "defersSystemGestures(on:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn defers_system_gestures(self, platform: Platform, edges: &EdgeSet) -> SomeView {
        let _ = edges;
        platform.never()
    }

    /// `SwiftUI.View.searchDictationBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "searchDictationBehavior(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn search_dictation_behavior(
        self,
        platform: Platform,
        dictation_behavior: &TextInputDictationBehavior,
    ) -> SomeView {
        let _ = dictation_behavior;
        platform.never()
    }

    /// `SwiftUI.View.defaultAdaptableTabBarPlacement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "defaultAdaptableTabBarPlacement(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    fn default_adaptable_tab_bar_placement(
        self,
        platform: Platform,
        default_placement: &AdaptableTabBarPlacement,
    ) -> SomeView {
        let _ = default_placement;
        platform.never()
    }
}

/// `some SwiftUI.View`: a value only Swift knows the type of.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.View"))]
pub struct SomeView {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.View` to `SwiftUI.View`.
impl View for SomeView {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.EmptyView` to `SwiftUI.View`.
impl View for () {
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 2` to `SwiftUI.View`.
impl<Part0: View, Part1: View> View for (Part0, Part1) {
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 3` to `SwiftUI.View`.
impl<Part0: View, Part1: View, Part2: View> View for (Part0, Part1, Part2) {
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 4` to `SwiftUI.View`.
impl<Part0: View, Part1: View, Part2: View, Part3: View> View for (Part0, Part1, Part2, Part3) {
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 5` to `SwiftUI.View`.
impl<Part0: View, Part1: View, Part2: View, Part3: View, Part4: View> View
    for (Part0, Part1, Part2, Part3, Part4)
{
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 6` to `SwiftUI.View`.
impl<Part0: View, Part1: View, Part2: View, Part3: View, Part4: View, Part5: View> View
    for (Part0, Part1, Part2, Part3, Part4, Part5)
{
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 7` to `SwiftUI.View`.
impl<Part0: View, Part1: View, Part2: View, Part3: View, Part4: View, Part5: View, Part6: View> View
    for (Part0, Part1, Part2, Part3, Part4, Part5, Part6)
{
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 8` to `SwiftUI.View`.
impl<
    Part0: View,
    Part1: View,
    Part2: View,
    Part3: View,
    Part4: View,
    Part5: View,
    Part6: View,
    Part7: View,
> View for (Part0, Part1, Part2, Part3, Part4, Part5, Part6, Part7)
{
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 9` to `SwiftUI.View`.
impl<
    Part0: View,
    Part1: View,
    Part2: View,
    Part3: View,
    Part4: View,
    Part5: View,
    Part6: View,
    Part7: View,
    Part8: View,
> View
    for (
        Part0,
        Part1,
        Part2,
        Part3,
        Part4,
        Part5,
        Part6,
        Part7,
        Part8,
    )
{
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.TupleView of 10` to `SwiftUI.View`.
impl<
    Part0: View,
    Part1: View,
    Part2: View,
    Part3: View,
    Part4: View,
    Part5: View,
    Part6: View,
    Part7: View,
    Part8: View,
    Part9: View,
> View
    for (
        Part0,
        Part1,
        Part2,
        Part3,
        Part4,
        Part5,
        Part6,
        Part7,
        Part8,
        Part9,
    )
{
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `Swift.Optional` to `SwiftUI.View`.
impl<Wrapped: View> View for Option<Wrapped> {
    fn body(&self, main: MainThread) -> impl View {
        main.never::<SomeView>()
    }
}
