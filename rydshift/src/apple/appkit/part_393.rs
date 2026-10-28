// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSplitViewController {
    /// `AppKit.NSSplitViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSplitViewController {
        main.never()
    }

    /// `AppKit.NSSplitViewController.splitView(_:constrainMinCoordinate:ofSubviewAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:constrainMinCoordinate:ofSubviewAt:)")
    )]
    pub fn split_view_constrain_min_coordinate_of_subview_at(
        &self,
        split_view: &NsSplitView,
        proposed_minimum_position: f64,
        divider_index: isize,
    ) -> f64 {
        let _ = (split_view, proposed_minimum_position, divider_index);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitView(_:constrainMaxCoordinate:ofSubviewAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:constrainMaxCoordinate:ofSubviewAt:)")
    )]
    pub fn split_view_constrain_max_coordinate_of_subview_at(
        &self,
        split_view: &NsSplitView,
        proposed_maximum_position: f64,
        divider_index: isize,
    ) -> f64 {
        let _ = (split_view, proposed_maximum_position, divider_index);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitView(_:constrainSplitPosition:ofSubviewAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:constrainSplitPosition:ofSubviewAt:)")
    )]
    pub fn split_view_constrain_split_position_of_subview_at(
        &self,
        split_view: &NsSplitView,
        proposed_position: f64,
        divider_index: isize,
    ) -> f64 {
        let _ = (split_view, proposed_position, divider_index);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitView(_:resizeSubviewsWithOldSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:resizeSubviewsWithOldSize:)")
    )]
    pub fn split_view_resize_subviews_with_old_size(
        &self,
        split_view: &NsSplitView,
        old_size: CgSize,
    ) {
        let _ = (split_view, old_size);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitView(_:shouldAdjustSizeOfSubview:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:shouldAdjustSizeOfSubview:)")
    )]
    pub fn split_view_should_adjust_size_of_subview(
        &self,
        split_view: &NsSplitView,
        view: &NsView,
    ) -> bool {
        let _ = (split_view, view);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitViewWillResizeSubviews(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitViewWillResizeSubviews(_:)")
    )]
    pub fn split_view_will_resize_subviews(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitViewDidResizeSubviews(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitViewDidResizeSubviews(_:)")
    )]
    pub fn split_view_did_resize_subviews(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }
}

/// `any AppKit.NSSplitViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSplitViewDelegate")
)]
pub struct AnyNsSplitViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSplitViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSplitViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSplitViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSplitViewDelegate {
    /// An object that conforms to `AppKit.NSSplitViewDelegate` by `value`'s impl of `NsSplitViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSplitViewDelegate>(main: MainThread, value: T) -> AnyNsSplitViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSSplitViewDelegate`, which a type conforms to through an adapter: `AnyNsSplitViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSSplitViewDelegate"))]
pub trait NsSplitViewDelegate: Sized + 'static {
    optional_requirement!("splitView(_:additionalEffectiveRectOfDividerAt:)" fn split_view_additional_effective_rect_of_divider_at(&self, main: MainThread, split_view: NsSplitView, divider_index: isize) -> CgRect);
    optional_requirement!("splitView(_:canCollapseSubview:)" fn split_view_can_collapse_subview(&self, main: MainThread, split_view: NsSplitView, subview: NsView) -> bool);
    optional_requirement!("splitViewDidResizeSubviews(_:)" fn split_view_did_resize_subviews(&self, main: MainThread, notification: Notification));
    optional_requirement!("splitView(_:effectiveRect:forDrawnRect:ofDividerAt:)" fn split_view_effective_rect_for_drawn_rect_of_divider_at(&self, main: MainThread, split_view: NsSplitView, proposed_effective_rect: CgRect, drawn_rect: CgRect, divider_index: isize) -> CgRect);
    optional_requirement!("splitView(_:resizeSubviewsWithOldSize:)" fn split_view_resize_subviews_with_old_size(&self, main: MainThread, split_view: NsSplitView, old_size: CgSize));
    optional_requirement!("splitView(_:shouldAdjustSizeOfSubview:)" fn split_view_should_adjust_size_of_subview(&self, main: MainThread, split_view: NsSplitView, view: NsView) -> bool);
    optional_requirement!("splitView(_:shouldHideDividerAt:)" fn split_view_should_hide_divider_at(&self, main: MainThread, split_view: NsSplitView, divider_index: isize) -> bool);
    optional_requirement!("splitViewWillResizeSubviews(_:)" fn split_view_will_resize_subviews(&self, main: MainThread, notification: Notification));
}

/// `AppKit.NSSplitView.DividerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSplitView.DividerStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSplitViewDividerStyle(pub isize);

impl NsSplitViewDividerStyle {
    /// `AppKit.NSSplitView.DividerStyle.thick`.
    pub const THICK: NsSplitViewDividerStyle = NsSplitViewDividerStyle(1);

    /// `AppKit.NSSplitView.DividerStyle.thin`.
    pub const THIN: NsSplitViewDividerStyle = NsSplitViewDividerStyle(2);

    /// `AppKit.NSSplitView.DividerStyle.paneSplitter`.
    pub const PANE_SPLITTER: NsSplitViewDividerStyle = NsSplitViewDividerStyle(3);
}
