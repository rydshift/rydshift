// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSplitViewController {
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

/// `AppKit.NSSplitView.DividerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSplitView.DividerStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSplitViewDividerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "thick"))]
    Thick,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "thin"))]
    Thin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "paneSplitter"))]
    PaneSplitter,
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

impl NsSplitViewItem {
    /// `AppKit.NSSplitViewItem.init(viewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(viewController:)"))]
    pub fn with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsSplitViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.init(sidebarWithViewController:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(sidebarWithViewController:)")
    )]
    pub fn with_sidebar_with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsSplitViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.init(contentListWithViewController:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentListWithViewController:)")
    )]
    pub fn with_content_list_with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsSplitViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.init(inspectorWithViewController:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(inspectorWithViewController:)")
    )]
    pub fn with_inspector_with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsSplitViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSSplitViewItem.behavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavior"))]
    pub fn behavior(&self) -> NsSplitViewItemBehavior {
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController"))]
    pub fn view_controller(&self) -> NsViewController {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController", set))]
    pub fn set_view_controller(&self, value: &NsViewController) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.isCollapsed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCollapsed"))]
    pub fn is_collapsed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewItem.isCollapsed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCollapsed", set))]
    pub fn set_is_collapsed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewItem.canCollapse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canCollapse"))]
    pub fn can_collapse(&self) -> bool {
        match self.absent {}
    }
}
