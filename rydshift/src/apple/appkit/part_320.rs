// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsScrollView {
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

    /// Sets `AppKit.NSScrollView.verticalRulerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "verticalRulerView", set))]
    pub fn set_vertical_ruler_view(&self, value: Option<&NsRulerView>) {
        let _ = value;
        match self.absent {}
    }
}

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
