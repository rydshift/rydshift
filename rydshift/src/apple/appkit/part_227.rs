// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopover {
    /// Sets `AppKit.NSPopover.contentViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentViewController", set)
    )]
    pub fn set_content_view_controller(&self, value: Option<&NsViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize", set))]
    pub fn set_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.isShown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isShown"))]
    pub fn is_shown(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.isDetached`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDetached"))]
    pub fn is_detached(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.positioningRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positioningRect"))]
    pub fn positioning_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.positioningRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "positioningRect", set))]
    pub fn set_positioning_rect(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.hasFullSizeContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasFullSizeContent"))]
    pub fn has_full_size_content(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopover.hasFullSizeContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasFullSizeContent", set))]
    pub fn set_has_full_size_content(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopover.show(relativeTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "show(relativeTo:)"))]
    pub fn show(&self, toolbar_item: &NsToolbarItem) {
        let _ = toolbar_item;
        match self.absent {}
    }
}

impl NsPopover {
    /// `AppKit.NSPopover.performClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performClose(_:)"))]
    pub fn perform_close(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSPopover.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopover.closeReasonUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "closeReasonUserInfoKey")
    )]
    pub fn close_reason_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSPopover.willShowNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willShowNotification")
    )]
    pub fn will_show_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopover.didShowNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didShowNotification")
    )]
    pub fn did_show_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopover.willCloseNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willCloseNotification")
    )]
    pub fn will_close_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopover.didCloseNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didCloseNotification")
    )]
    pub fn did_close_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

/// `AppKit.NSPopover.Behavior`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSPopover.Behavior"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPopoverBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "applicationDefined"))]
    ApplicationDefined,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "transient"))]
    Transient,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "semitransient"))]
    Semitransient,
}

/// `AppKit.NSPopover.CloseReason`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPopover.CloseReason")
)]
pub struct NsPopoverCloseReason {
    pub(crate) absent: Absent,
}

impl Clone for NsPopoverCloseReason {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPopoverCloseReason {
    /// `AppKit.NSPopover.CloseReason.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsPopoverCloseReason {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSPopover.CloseReason.standard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standard", main_actor)
    )]
    pub fn standard(main: MainThread) -> NsPopoverCloseReason {
        main.never()
    }

    /// `AppKit.NSPopover.CloseReason.detachToWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "detachToWindow", main_actor)
    )]
    pub fn detach_to_window(main: MainThread) -> NsPopoverCloseReason {
        main.never()
    }
}

/// `AppKit.NSPopoverTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPopoverTouchBarItem", main_actor)
)]
pub struct NsPopoverTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPopoverTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPopoverTouchBarItem {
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

    /// The value, where `object` is a `AppKit.NSPopoverTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPopoverTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPopoverTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
