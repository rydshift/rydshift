// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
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

    /// `UIKit.UIViewController.preferredFocusEnvironments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredFocusEnvironments")
    )]
    pub fn preferred_focus_environments(&self) -> Vec<AnyUiFocusEnvironment> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.parentFocusEnvironment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parentFocusEnvironment"))]
    pub fn parent_focus_environment(&self) -> Option<AnyUiFocusEnvironment> {
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.focusItemContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusItemContainer"))]
    pub fn focus_item_container(&self) -> Option<AnyUiFocusItemContainer> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsFocusUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsFocusUpdate()"))]
    pub fn set_needs_focus_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateFocusIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFocusIfNeeded()"))]
    pub fn update_focus_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.shouldUpdateFocus(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldUpdateFocus(in:)"))]
    pub fn should_update_focus(&self, context: &UiFocusUpdateContext) -> bool {
        let _ = context;
        match self.absent {}
    }

    /// `UIKit.UIViewController.didUpdateFocus(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didUpdateFocus(in:with:)"))]
    pub fn did_update_focus(
        &self,
        context: &UiFocusUpdateContext,
        coordinator: &UiFocusAnimationCoordinator,
    ) {
        let _ = (context, coordinator);
        match self.absent {}
    }

    /// `UIKit.UIViewController.restorationParent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "restorationParent"))]
    pub fn restoration_parent(&self) -> Option<AnyUiStateRestoring> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// `UIKit.UIViewController.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIViewController.beginRequest(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginRequest(with:)"))]
    pub fn begin_request(&self, context: &NsExtensionContext) {
        let _ = context;
        match self.absent {}
    }
}

/// `any UIKit.UIViewControllerAnimatedTransitioning`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewControllerAnimatedTransitioning", main_actor)
)]
pub struct AnyUiViewControllerAnimatedTransitioning {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewControllerAnimatedTransitioning {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewControllerAnimatedTransitioning {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewControllerAnimatedTransitioning) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiViewControllerAnimatedTransitioning {
    /// An object that conforms to `UIKit.UIViewControllerAnimatedTransitioning` by `value`'s impl of `UiViewControllerAnimatedTransitioning`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiViewControllerAnimatedTransitioning>(
        main: MainThread,
        value: T,
    ) -> AnyUiViewControllerAnimatedTransitioning {
        let _ = value;
        main.never()
    }
}
