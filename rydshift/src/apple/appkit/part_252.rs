// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScreen {
    /// `AppKit.NSScreen.maximumFramesPerSecond`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumFramesPerSecond"))]
    pub fn maximum_frames_per_second(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSScreen.minimumRefreshInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumRefreshInterval"))]
    pub fn minimum_refresh_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSScreen.maximumRefreshInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumRefreshInterval"))]
    pub fn maximum_refresh_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSScreen.displayUpdateGranularity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayUpdateGranularity"))]
    pub fn display_update_granularity(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSScreen.lastDisplayUpdateTimestamp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lastDisplayUpdateTimestamp")
    )]
    pub fn last_display_update_timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSScreen.colorSpaceDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "colorSpaceDidChangeNotification")
    )]
    pub fn color_space_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSScreen.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsScreen {
        platform.never()
    }
}

/// `AppKit.NSScrollView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrollView", main_actor)
)]
pub struct NsScrollView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrollView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrollView {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSScrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrollView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrollView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrollView {
    /// `AppKit.NSScrollView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrollView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrollView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScrollView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrollView.documentVisibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentVisibleRect"))]
    pub fn document_visible_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSScrollView.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSScrollView.documentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentView"))]
    pub fn document_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.documentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentView", set))]
    pub fn set_document_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> NsClipView {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView", set))]
    pub fn set_content_view(&self, value: &NsClipView) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.documentCursor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentCursor"))]
    pub fn document_cursor(&self) -> Option<NsCursor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.documentCursor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentCursor", set))]
    pub fn set_document_cursor(&self, value: Option<&NsCursor>) {
        let _ = value;
        match self.absent {}
    }
}
