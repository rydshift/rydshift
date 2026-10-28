// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPanel {
    /// `AppKit.NSPanel.isFloatingPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFloatingPanel"))]
    pub fn is_floating_panel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPanel.isFloatingPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFloatingPanel", set))]
    pub fn set_is_floating_panel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPanel.becomesKeyOnlyIfNeeded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "becomesKeyOnlyIfNeeded"))]
    pub fn becomes_key_only_if_needed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPanel.becomesKeyOnlyIfNeeded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "becomesKeyOnlyIfNeeded", set)
    )]
    pub fn set_becomes_key_only_if_needed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPanel.worksWhenModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "worksWhenModal"))]
    pub fn works_when_modal(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPanel.worksWhenModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "worksWhenModal", set))]
    pub fn set_works_when_modal(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPanel.init(contentRect:styleMask:backing:defer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer(
        main: MainThread,
        content_rect: CgRect,
        style: &NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
    ) -> NsPanel {
        let _ = (content_rect, style, backing_store_type, flag);
        main.never()
    }

    /// `AppKit.NSPanel.init(contentRect:styleMask:backing:defer:screen:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:screen:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer_screen(
        main: MainThread,
        content_rect: CgRect,
        style: &NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
        screen: Option<&NsScreen>,
    ) -> NsPanel {
        let _ = (content_rect, style, backing_store_type, flag, screen);
        main.never()
    }

    /// `AppKit.NSPanel.init(contentViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentViewController:)"))]
    pub fn with_content_view_controller(
        main: MainThread,
        content_view_controller: &NsViewController,
    ) -> NsPanel {
        let _ = content_view_controller;
        main.never()
    }

    /// `AppKit.NSPanel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPanel {
        main.never()
    }
}

/// `AppKit.NSParagraphStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSParagraphStyle"))]
pub struct NsParagraphStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsParagraphStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsParagraphStyle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSParagraphStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsParagraphStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsParagraphStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsParagraphStyle {
    /// `AppKit.NSParagraphStyle.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsParagraphStyle {
        platform.never()
    }

    /// `AppKit.NSParagraphStyle.defaultWritingDirection(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "defaultWritingDirection(forLanguage:)")
    )]
    pub fn default_writing_direction(
        platform: Platform,
        language_name: Option<&str>,
    ) -> NsWritingDirection {
        let _ = language_name;
        platform.never()
    }

    /// `AppKit.NSParagraphStyle.lineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineSpacing"))]
    pub fn line_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.paragraphSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacing"))]
    pub fn paragraph_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.headIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headIndent"))]
    pub fn head_indent(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.tailIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tailIndent"))]
    pub fn tail_indent(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.firstLineHeadIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstLineHeadIndent"))]
    pub fn first_line_head_indent(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.minimumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineHeight"))]
    pub fn minimum_line_height(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.maximumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumLineHeight"))]
    pub fn maximum_line_height(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }
}
