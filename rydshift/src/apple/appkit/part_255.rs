// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScrollView {
    /// Sets `AppKit.NSScrollView.scrollerInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollerInsets", set))]
    pub fn set_scroller_insets(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.rulersVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rulersVisible"))]
    pub fn rulers_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.rulersVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rulersVisible", set))]
    pub fn set_rulers_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.hasHorizontalRuler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasHorizontalRuler"))]
    pub fn has_horizontal_ruler(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.hasHorizontalRuler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasHorizontalRuler", set))]
    pub fn set_has_horizontal_ruler(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.hasVerticalRuler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalRuler"))]
    pub fn has_vertical_ruler(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.hasVerticalRuler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalRuler", set))]
    pub fn set_has_vertical_ruler(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.horizontalRulerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalRulerView"))]
    pub fn horizontal_ruler_view(&self) -> Option<NsRulerView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrollView.horizontalRulerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontalRulerView", set))]
    pub fn set_horizontal_ruler_view(&self, value: Option<&NsRulerView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrollView.verticalRulerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalRulerView"))]
    pub fn vertical_ruler_view(&self) -> Option<NsRulerView> {
        match self.absent {}
    }
}

impl NsScrollView {
    /// Sets `AppKit.NSScrollView.verticalRulerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalRulerView", set))]
    pub fn set_vertical_ruler_view(&self, value: Option<&NsRulerView>) {
        let _ = value;
        match self.absent {}
    }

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
}

/// `AppKit.NSScrollView.Elasticity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSScrollView.Elasticity")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsScrollViewElasticity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "allowed"))]
    Allowed,
}

/// `AppKit.NSScrollView.FindBarPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSScrollView.FindBarPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsScrollViewFindBarPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "aboveHorizontalRuler"))]
    AboveHorizontalRuler,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "aboveContent"))]
    AboveContent,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "belowContent"))]
    BelowContent,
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
