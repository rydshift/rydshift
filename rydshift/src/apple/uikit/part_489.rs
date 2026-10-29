// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.setNeedsUpdateOfHomeIndicatorAutoHidden()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateOfHomeIndicatorAutoHidden()")
    )]
    pub fn set_needs_update_of_home_indicator_auto_hidden(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childViewControllerForPointerLock`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "childViewControllerForPointerLock")
    )]
    pub fn child_view_controller_for_pointer_lock(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.prefersPointerLocked`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersPointerLocked"))]
    pub fn prefers_pointer_locked(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateOfPrefersPointerLocked()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateOfPrefersPointerLocked()")
    )]
    pub fn set_needs_update_of_prefers_pointer_locked(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateContentUnavailableConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsUpdateContentUnavailableConfiguration()")
    )]
    pub fn set_needs_update_content_unavailable_configuration(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.childForInterfaceOrientationLock`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "childForInterfaceOrientationLock",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn child_for_interface_orientation_lock(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> Option<UiViewController> {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.prefersInterfaceOrientationLocked`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prefersInterfaceOrientationLocked",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn prefers_interface_orientation_locked(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateOfPrefersInterfaceOrientationLocked()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setNeedsUpdateOfPrefersInterfaceOrientationLocked()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_needs_update_of_prefers_interface_orientation_locked(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateTraitsIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateTraitsIfNeeded()"))]
    pub fn update_traits_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.showDetailTargetDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "showDetailTargetDidChangeNotification",
            nonisolated
        )
    )]
    pub fn show_detail_target_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.hierarchyInconsistencyException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hierarchyInconsistencyException")
    )]
    pub fn hierarchy_inconsistency_exception(main: MainThread) -> NsExceptionName {
        main.never()
    }

    /// `UIKit.UIViewController.childViewControllerForTouchBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "childViewControllerForTouchBar",
            available = "macCatalyst 18.0"
        )
    )]
    pub fn child_view_controller_for_touch_bar(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsTouchBarUpdate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsTouchBarUpdate()", available = "macCatalyst 18.0")
    )]
    pub fn set_needs_touch_bar_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiViewController {
        main.never()
    }

    /// `UIKit.UIViewController.preferredContentSizeDidChange(forChildContentContainer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preferredContentSizeDidChange(forChildContentContainer:)")
    )]
    pub fn preferred_content_size_did_change(&self, container: &AnyUiContentContainer) {
        let _ = container;
        match self.absent {}
    }

    /// `UIKit.UIViewController.systemLayoutFittingSizeDidChange(forChildContentContainer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "systemLayoutFittingSizeDidChange(forChildContentContainer:)"
        )
    )]
    pub fn system_layout_fitting_size_did_change(&self, container: &AnyUiContentContainer) {
        let _ = container;
        match self.absent {}
    }

    /// `UIKit.UIViewController.size(forChildContentContainer:withParentContainerSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "size(forChildContentContainer:withParentContainerSize:)")
    )]
    pub fn size(&self, container: &AnyUiContentContainer, parent_size: CgSize) -> CgSize {
        let _ = (container, parent_size);
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewWillTransition(to:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "viewWillTransition(to:with:)")
    )]
    pub fn view_will_transition(
        &self,
        size: CgSize,
        coordinator: &AnyUiViewControllerTransitionCoordinator,
    ) {
        let _ = (size, coordinator);
        match self.absent {}
    }

    /// `UIKit.UIViewController.willTransition(to:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willTransition(to:with:)"))]
    pub fn will_transition(
        &self,
        new_collection: &UiTraitCollection,
        coordinator: &AnyUiViewControllerTransitionCoordinator,
    ) {
        let _ = (new_collection, coordinator);
        match self.absent {}
    }

    /// `UIKit.UIViewController.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, environment: &AnyUiFocusEnvironment) -> bool {
        let _ = environment;
        match self.absent {}
    }
}
