// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPresentationController {
    /// `UIKit.UIPresentationController.dismissalTransitionWillBegin()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dismissalTransitionWillBegin()")
    )]
    pub fn dismissal_transition_will_begin(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.dismissalTransitionDidEnd(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dismissalTransitionDidEnd(_:)")
    )]
    pub fn dismissal_transition_did_end(&self, completed: bool) {
        let _ = completed;
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.backgroundEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundEffect", available = "iOS 26.1")
    )]
    pub fn background_effect(&self, since: SinceIos26_1) -> Option<UiVisualEffect> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIPresentationController.backgroundEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundEffect", set, available = "iOS 26.1")
    )]
    pub fn set_background_effect(&self, since: SinceIos26_1, value: Option<&UiVisualEffect>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPresentationController {
        main.never()
    }

    /// `UIKit.UIPresentationController.preferredContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredContentSize"))]
    pub fn preferred_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.preferredContentSizeDidChange(forChildContentContainer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preferredContentSizeDidChange(forChildContentContainer:)")
    )]
    pub fn preferred_content_size_did_change(&self, container: &AnyUiContentContainer) {
        let _ = container;
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.systemLayoutFittingSizeDidChange(forChildContentContainer:)`.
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

    /// `UIKit.UIPresentationController.size(forChildContentContainer:withParentContainerSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "size(forChildContentContainer:withParentContainerSize:)")
    )]
    pub fn size(&self, container: &AnyUiContentContainer, parent_size: CgSize) -> CgSize {
        let _ = (container, parent_size);
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.viewWillTransition(to:with:)`.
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
}

impl UiPresentationController {
    /// `UIKit.UIPresentationController.willTransition(to:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willTransition(to:with:)"))]
    pub fn will_transition(
        &self,
        new_collection: &UiTraitCollection,
        coordinator: &AnyUiViewControllerTransitionCoordinator,
    ) {
        let _ = (new_collection, coordinator);
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, environment: &AnyUiFocusEnvironment) -> bool {
        let _ = environment;
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.preferredFocusEnvironments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredFocusEnvironments")
    )]
    pub fn preferred_focus_environments(&self) -> Vec<AnyUiFocusEnvironment> {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.parentFocusEnvironment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parentFocusEnvironment"))]
    pub fn parent_focus_environment(&self) -> Option<AnyUiFocusEnvironment> {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.focusItemContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusItemContainer"))]
    pub fn focus_item_container(&self) -> Option<AnyUiFocusItemContainer> {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.setNeedsFocusUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsFocusUpdate()"))]
    pub fn set_needs_focus_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.updateFocusIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFocusIfNeeded()"))]
    pub fn update_focus_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.shouldUpdateFocus(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldUpdateFocus(in:)"))]
    pub fn should_update_focus(&self, context: &UiFocusUpdateContext) -> bool {
        let _ = context;
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.didUpdateFocus(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didUpdateFocus(in:with:)"))]
    pub fn did_update_focus(
        &self,
        context: &UiFocusUpdateContext,
        coordinator: &UiFocusAnimationCoordinator,
    ) {
        let _ = (context, coordinator);
        match self.absent {}
    }

    /// `UIKit.UIPresentationController.focusGroupIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupIdentifier"))]
    pub fn focus_group_identifier(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UiPresentationController {
    /// `UIKit.UIPresentationController.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }
}

/// `UIKit.UIPress`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPress"))]
pub struct UiPress {
    pub(crate) absent: Absent,
}

impl Clone for UiPress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPress {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPress> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPress) -> bool {
        let _ = other;
        match self.absent {}
    }
}
