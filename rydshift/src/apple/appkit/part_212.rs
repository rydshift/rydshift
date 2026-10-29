// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGridView {
    /// `AppKit.NSGridView.mergeCells(inHorizontalRange:verticalRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mergeCells(inHorizontalRange:verticalRange:)")
    )]
    pub fn merge_cells(&self, h_range: NsRange, v_range: NsRange) {
        let _ = (h_range, v_range);
        match self.absent {}
    }

    /// `AppKit.NSGridView.sizedForContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sizedForContent"))]
    pub fn sized_for_content(main: MainThread) -> f64 {
        main.never()
    }

    /// `AppKit.NSGridView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsGridView {
        main.never()
    }
}

/// `AppKit.NSGroupTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSGroupTouchBarItem", main_actor)
)]
pub struct NsGroupTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsGroupTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsGroupTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGroupTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGroupTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGroupTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGroupTouchBarItem {
    /// `AppKit.NSGroupTouchBarItem.init(identifier:items:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:items:)"))]
    pub fn with_identifier_items(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
        items: &[&NsTouchBarItem],
    ) -> NsGroupTouchBarItem {
        let _ = (identifier, items);
        main.never()
    }

    /// `AppKit.NSGroupTouchBarItem.init(identifier:items:allowedCompressionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(identifier:items:allowedCompressionOptions:)")
    )]
    pub fn with_identifier_items_allowed_compression_options(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
        items: &[&NsTouchBarItem],
        allowed_compression_options: &NsUserInterfaceCompressionOptions,
    ) -> NsGroupTouchBarItem {
        let _ = (identifier, items, allowed_compression_options);
        main.never()
    }

    /// `AppKit.NSGroupTouchBarItem.init(alertStyleWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(alertStyleWithIdentifier:)")
    )]
    pub fn with_alert_style_with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsGroupTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSGroupTouchBarItem.groupTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupTouchBar"))]
    pub fn group_touch_bar(&self) -> NsTouchBar {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.groupTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupTouchBar", set))]
    pub fn set_group_touch_bar(&self, value: &NsTouchBar) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.groupUserInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "groupUserInterfaceLayoutDirection")
    )]
    pub fn group_user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.groupUserInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "groupUserInterfaceLayoutDirection", set)
    )]
    pub fn set_group_user_interface_layout_direction(&self, value: NsUserInterfaceLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.prefersEqualWidths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersEqualWidths"))]
    pub fn prefers_equal_widths(&self) -> bool {
        match self.absent {}
    }
}

impl NsGroupTouchBarItem {
    /// Sets `AppKit.NSGroupTouchBarItem.prefersEqualWidths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersEqualWidths", set))]
    pub fn set_prefers_equal_widths(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.preferredItemWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredItemWidth"))]
    pub fn preferred_item_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.preferredItemWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredItemWidth", set))]
    pub fn set_preferred_item_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.effectiveCompressionOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "effectiveCompressionOptions")
    )]
    pub fn effective_compression_options(&self) -> NsUserInterfaceCompressionOptions {
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.prioritizedCompressionOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prioritizedCompressionOptions")
    )]
    pub fn prioritized_compression_options(&self) -> Vec<NsUserInterfaceCompressionOptions> {
        match self.absent {}
    }

    /// Sets `AppKit.NSGroupTouchBarItem.prioritizedCompressionOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prioritizedCompressionOptions", set)
    )]
    pub fn set_prioritized_compression_options(
        &self,
        value: &[&NsUserInterfaceCompressionOptions],
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGroupTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsGroupTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSGroupTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsGroupTouchBarItem> {
        let _ = coder;
        main.never()
    }
}
