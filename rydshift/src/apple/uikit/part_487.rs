// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.extendedLayoutIncludesOpaqueBars`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "extendedLayoutIncludesOpaqueBars")
    )]
    pub fn extended_layout_includes_opaque_bars(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.extendedLayoutIncludesOpaqueBars`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "extendedLayoutIncludesOpaqueBars", set)
    )]
    pub fn set_extended_layout_includes_opaque_bars(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setContentScrollView(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentScrollView(_:for:)")
    )]
    pub fn set_content_scroll_view_for(
        &self,
        scroll_view: Option<&UiScrollView>,
        edge: NsDirectionalRectEdge,
    ) {
        let _ = (scroll_view, edge);
        match self.absent {}
    }

    /// `UIKit.UIViewController.contentScrollView(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contentScrollView(for:)"))]
    pub fn content_scroll_view(&self, edge: NsDirectionalRectEdge) -> Option<UiScrollView> {
        let _ = edge;
        match self.absent {}
    }

    /// `UIKit.UIViewController.preferredContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredContentSize"))]
    pub fn preferred_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.preferredContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredContentSize", set))]
    pub fn set_preferred_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.preferredStatusBarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredStatusBarStyle"))]
    pub fn preferred_status_bar_style(&self) -> UiStatusBarStyle {
        match self.absent {}
    }

    /// `UIKit.UIViewController.prefersStatusBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersStatusBarHidden"))]
    pub fn prefers_status_bar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.preferredStatusBarUpdateAnimation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredStatusBarUpdateAnimation")
    )]
    pub fn preferred_status_bar_update_animation(&self) -> UiStatusBarAnimation {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsStatusBarAppearanceUpdate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsStatusBarAppearanceUpdate()")
    )]
    pub fn set_needs_status_bar_appearance_update(&self) {
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.show(_:sender:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "show(_:sender:)"))]
    pub fn show(&self, vc: &UiViewController, sender: Option<&NsObject>) {
        let _ = (vc, sender);
        match self.absent {}
    }

    /// `UIKit.UIViewController.showDetailViewController(_:sender:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showDetailViewController(_:sender:)")
    )]
    pub fn show_detail_view_controller(&self, vc: &UiViewController, sender: Option<&NsObject>) {
        let _ = (vc, sender);
        match self.absent {}
    }

    /// `UIKit.UIViewController.overrideUserInterfaceStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overrideUserInterfaceStyle")
    )]
    pub fn override_user_interface_style(&self) -> UiUserInterfaceStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.overrideUserInterfaceStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overrideUserInterfaceStyle", set)
    )]
    pub fn set_override_user_interface_style(&self, value: UiUserInterfaceStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.supportedInterfaceOrientations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportedInterfaceOrientations")
    )]
    pub fn supported_interface_orientations(&self) -> UiInterfaceOrientationMask {
        match self.absent {}
    }

    /// `UIKit.UIViewController.preferredInterfaceOrientationForPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredInterfaceOrientationForPresentation")
    )]
    pub fn preferred_interface_orientation_for_presentation(&self) -> UiInterfaceOrientation {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateOfSupportedInterfaceOrientations()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateOfSupportedInterfaceOrientations()")
    )]
    pub fn set_needs_update_of_supported_interface_orientations(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing"))]
    pub fn is_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing", set))]
    pub fn set_is_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setEditing(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEditing(_:animated:)"))]
    pub fn set_editing(&self, editing: bool, animated: bool) {
        let _ = (editing, animated);
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.editButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editButtonItem"))]
    pub fn edit_button_item(&self) -> UiBarButtonItem {
        match self.absent {}
    }

    /// `UIKit.UIViewController.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children"))]
    pub fn children(&self) -> Vec<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.addChild(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addChild(_:)"))]
    pub fn add_child(&self, child_controller: &UiViewController) {
        let _ = child_controller;
        match self.absent {}
    }

    /// `UIKit.UIViewController.removeFromParent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFromParent()"))]
    pub fn remove_from_parent(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.beginAppearanceTransition(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginAppearanceTransition(_:animated:)")
    )]
    pub fn begin_appearance_transition(&self, is_appearing: bool, animated: bool) {
        let _ = (is_appearing, animated);
        match self.absent {}
    }

    /// `UIKit.UIViewController.endAppearanceTransition()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endAppearanceTransition()"))]
    pub fn end_appearance_transition(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childForStatusBarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childForStatusBarStyle"))]
    pub fn child_for_status_bar_style(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childForStatusBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childForStatusBarHidden"))]
    pub fn child_for_status_bar_hidden(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.shouldAutomaticallyForwardAppearanceMethods`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldAutomaticallyForwardAppearanceMethods")
    )]
    pub fn should_automatically_forward_appearance_methods(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.willMove(toParent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(toParent:)"))]
    pub fn will_move(&self, parent: Option<&UiViewController>) {
        let _ = parent;
        match self.absent {}
    }
}
