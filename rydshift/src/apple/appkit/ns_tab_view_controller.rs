// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTabViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTabViewController", main_actor)
)]
pub struct NsTabViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTabViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTabViewController {
    /// The value as a `AppKit.NSViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view_controller(&self) -> NsViewController {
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

    /// The value, where `object` is a `AppKit.NSTabViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTabViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTabViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTabViewController {
    /// `AppKit.NSTabViewController.tabStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStyle"))]
    pub fn tab_style(&self) -> NsTabViewControllerTabStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewController.tabStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStyle", set))]
    pub fn set_tab_style(&self, value: NsTabViewControllerTabStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabView"))]
    pub fn tab_view(&self) -> NsTabView {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewController.tabView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabView", set))]
    pub fn set_tab_view(&self, value: &NsTabView) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.transitionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionOptions"))]
    pub fn transition_options(&self) -> NsViewControllerTransitionOptions {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewController.transitionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionOptions", set))]
    pub fn set_transition_options(&self, value: &NsViewControllerTransitionOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.canPropagateSelectedChildViewControllerTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canPropagateSelectedChildViewControllerTitle")
    )]
    pub fn can_propagate_selected_child_view_controller_title(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewController.canPropagateSelectedChildViewControllerTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canPropagateSelectedChildViewControllerTitle", set)
    )]
    pub fn set_can_propagate_selected_child_view_controller_title(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabViewItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabViewItems"))]
    pub fn tab_view_items(&self) -> Vec<NsTabViewItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewController.tabViewItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabViewItems", set))]
    pub fn set_tab_view_items(&self, value: &[&NsTabViewItem]) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTabViewController {
    /// `AppKit.NSTabViewController.selectedTabViewItemIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTabViewItemIndex"))]
    pub fn selected_tab_view_item_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewController.selectedTabViewItemIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedTabViewItemIndex", set)
    )]
    pub fn set_selected_tab_view_item_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.addTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTabViewItem(_:)"))]
    pub fn add_tab_view_item(&self, tab_view_item: &NsTabViewItem) {
        let _ = tab_view_item;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.insertTabViewItem(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertTabViewItem(_:at:)"))]
    pub fn insert_tab_view_item(&self, tab_view_item: &NsTabViewItem, index: isize) {
        let _ = (tab_view_item, index);
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.removeTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTabViewItem(_:)"))]
    pub fn remove_tab_view_item(&self, tab_view_item: &NsTabViewItem) {
        let _ = tab_view_item;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabViewItem(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabViewItem(for:)"))]
    pub fn tab_view_item(&self, view_controller: &NsViewController) -> Option<NsTabViewItem> {
        let _ = view_controller;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.viewDidLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidLoad()"))]
    pub fn view_did_load(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabView(_:willSelect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabView(_:willSelect:)"))]
    pub fn tab_view_will_select(
        &self,
        tab_view: &NsTabView,
        tab_view_item: Option<&NsTabViewItem>,
    ) {
        let _ = (tab_view, tab_view_item);
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabView(_:didSelect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabView(_:didSelect:)"))]
    pub fn tab_view_did_select(&self, tab_view: &NsTabView, tab_view_item: Option<&NsTabViewItem>) {
        let _ = (tab_view, tab_view_item);
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabView(_:shouldSelect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabView(_:shouldSelect:)"))]
    pub fn tab_view_should_select(
        &self,
        tab_view: &NsTabView,
        tab_view_item: Option<&NsTabViewItem>,
    ) -> bool {
        let _ = (tab_view, tab_view_item);
        match self.absent {}
    }
}
