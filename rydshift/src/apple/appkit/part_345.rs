// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScrollView {
    /// `AppKit.NSScrollView.findBarPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findBarPosition"))]
    pub fn find_bar_position(&self) -> NsScrollViewFindBarPosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.findBarPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findBarPosition", set))]
    pub fn set_find_bar_position(&self, value: NsScrollViewFindBarPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.willStartLiveMagnifyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willStartLiveMagnifyNotification")
    )]
    pub fn will_start_live_magnify_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSScrollView.didEndLiveMagnifyNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndLiveMagnifyNotification")
    )]
    pub fn did_end_live_magnify_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSScrollView.willStartLiveScrollNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willStartLiveScrollNotification")
    )]
    pub fn will_start_live_scroll_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSScrollView.didLiveScrollNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didLiveScrollNotification")
    )]
    pub fn did_live_scroll_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSScrollView.didEndLiveScrollNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndLiveScrollNotification")
    )]
    pub fn did_end_live_scroll_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSScrollView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrollView {
        main.never()
    }

    /// `AppKit.NSScrollView.findBarView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findBarView"))]
    pub fn find_bar_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.findBarView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findBarView", set))]
    pub fn set_find_bar_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsScrollView {
    /// `AppKit.NSScrollView.isFindBarVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFindBarVisible"))]
    pub fn is_find_bar_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.isFindBarVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFindBarVisible", set))]
    pub fn set_is_find_bar_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.findBarViewDidChangeHeight()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "findBarViewDidChangeHeight()")
    )]
    pub fn find_bar_view_did_change_height(&self) {
        match self.absent {}
    }
}

/// `AppKit.NSScrollView.Elasticity`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSScrollView.Elasticity"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsScrollViewElasticity(pub isize);

impl NsScrollViewElasticity {
    /// `AppKit.NSScrollView.Elasticity.automatic`.
    pub const AUTOMATIC: NsScrollViewElasticity = NsScrollViewElasticity(0);

    /// `AppKit.NSScrollView.Elasticity.none`.
    pub const NONE: NsScrollViewElasticity = NsScrollViewElasticity(1);

    /// `AppKit.NSScrollView.Elasticity.allowed`.
    pub const ALLOWED: NsScrollViewElasticity = NsScrollViewElasticity(2);
}

/// `AppKit.NSScrollView.FindBarPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSScrollView.FindBarPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsScrollViewFindBarPosition(pub isize);

impl NsScrollViewFindBarPosition {
    /// `AppKit.NSScrollView.FindBarPosition.aboveHorizontalRuler`.
    pub const ABOVE_HORIZONTAL_RULER: NsScrollViewFindBarPosition = NsScrollViewFindBarPosition(0);

    /// `AppKit.NSScrollView.FindBarPosition.aboveContent`.
    pub const ABOVE_CONTENT: NsScrollViewFindBarPosition = NsScrollViewFindBarPosition(1);

    /// `AppKit.NSScrollView.FindBarPosition.belowContent`.
    pub const BELOW_CONTENT: NsScrollViewFindBarPosition = NsScrollViewFindBarPosition(2);
}

/// `AppKit.NSScroller`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScroller", main_actor)
)]
pub struct NsScroller {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScroller {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScroller {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScroller> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScroller) -> bool {
        let _ = other;
        match self.absent {}
    }
}
