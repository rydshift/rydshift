// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTabView {
    /// `AppKit.NSTabView.indexOfTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfTabViewItem(_:)"))]
    pub fn index_of_tab_view_item(&self, tab_view_item: &NsTabViewItem) -> isize {
        let _ = tab_view_item;
        match self.absent {}
    }

    /// `AppKit.NSTabView.tabViewItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabViewItem(at:)"))]
    pub fn tab_view_item_at_isize(&self, index: isize) -> NsTabViewItem {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSTabView.indexOfTabViewItem(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfTabViewItem(withIdentifier:)")
    )]
    pub fn index_of_tab_view_item_with_identifier(&self, identifier: &NsObject) -> isize {
        let _ = identifier;
        match self.absent {}
    }

    /// `AppKit.NSTabView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTabView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTabView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTabView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTabView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTabView {
        main.never()
    }
}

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
