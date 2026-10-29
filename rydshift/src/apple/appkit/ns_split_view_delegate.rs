// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSplitViewDelegate`, which a type conforms to through an adapter: `AnyNsSplitViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSSplitViewDelegate"))]
pub trait NsSplitViewDelegate: Sized + 'static {
    /// `AppKit.NSSplitViewDelegate.splitView(_:additionalEffectiveRectOfDividerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitView(_:additionalEffectiveRectOfDividerAt:)")
    )]
    fn split_view_additional_effective_rect_of_divider_at(
        &self,
        main: MainThread,
        split_view: NsSplitView,
        divider_index: isize,
    ) -> CgRect {
        let _ = (split_view, divider_index);
        main.never()
    }

    /// `AppKit.NSSplitViewDelegate.splitView(_:canCollapseSubview:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitView(_:canCollapseSubview:)")
    )]
    fn split_view_can_collapse_subview(
        &self,
        main: MainThread,
        split_view: NsSplitView,
        subview: NsView,
    ) -> bool {
        let _ = (split_view, subview);
        main.never()
    }

    /// `AppKit.NSSplitViewDelegate.splitViewDidResizeSubviews(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewDidResizeSubviews(_:)")
    )]
    fn split_view_did_resize_subviews(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSSplitViewDelegate.splitView(_:effectiveRect:forDrawnRect:ofDividerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitView(_:effectiveRect:forDrawnRect:ofDividerAt:)")
    )]
    fn split_view_effective_rect_for_drawn_rect_of_divider_at(
        &self,
        main: MainThread,
        split_view: NsSplitView,
        proposed_effective_rect: CgRect,
        drawn_rect: CgRect,
        divider_index: isize,
    ) -> CgRect {
        let _ = (
            split_view,
            proposed_effective_rect,
            drawn_rect,
            divider_index,
        );
        main.never()
    }

    /// `AppKit.NSSplitViewDelegate.splitView(_:resizeSubviewsWithOldSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitView(_:resizeSubviewsWithOldSize:)")
    )]
    fn split_view_resize_subviews_with_old_size(
        &self,
        main: MainThread,
        split_view: NsSplitView,
        old_size: CgSize,
    ) {
        let _ = (split_view, old_size);
        main.never()
    }

    /// `AppKit.NSSplitViewDelegate.splitView(_:shouldAdjustSizeOfSubview:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitView(_:shouldAdjustSizeOfSubview:)")
    )]
    fn split_view_should_adjust_size_of_subview(
        &self,
        main: MainThread,
        split_view: NsSplitView,
        view: NsView,
    ) -> bool {
        let _ = (split_view, view);
        main.never()
    }

    /// `AppKit.NSSplitViewDelegate.splitView(_:shouldHideDividerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitView(_:shouldHideDividerAt:)")
    )]
    fn split_view_should_hide_divider_at(
        &self,
        main: MainThread,
        split_view: NsSplitView,
        divider_index: isize,
    ) -> bool {
        let _ = (split_view, divider_index);
        main.never()
    }

    /// `AppKit.NSSplitViewDelegate.splitViewWillResizeSubviews(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "splitViewWillResizeSubviews(_:)")
    )]
    fn split_view_will_resize_subviews(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }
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

/// `AppKit.NSSplitViewItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSplitViewItem"))]
pub struct NsSplitViewItem {
    pub(crate) absent: Absent,
}

impl Clone for NsSplitViewItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSplitViewItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSplitViewItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSplitViewItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSplitViewItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
