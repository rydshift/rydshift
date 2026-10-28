// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFieldBehavior {
    /// `UIKit.UIFieldBehavior.vortexField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "vortexField()"))]
    pub fn vortex_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }

    /// `UIKit.UIFieldBehavior.radialGravityField(position:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "radialGravityField(position:)")
    )]
    pub fn radial_gravity_field(main: MainThread, position: CgPoint) -> UiFieldBehavior {
        let _ = position;
        main.never()
    }

    /// `UIKit.UIFieldBehavior.linearGravityField(direction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "linearGravityField(direction:)")
    )]
    pub fn linear_gravity_field(main: MainThread, direction: CgVector) -> UiFieldBehavior {
        let _ = direction;
        main.never()
    }

    /// `UIKit.UIFieldBehavior.velocityField(direction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "velocityField(direction:)")
    )]
    pub fn velocity_field(main: MainThread, direction: CgVector) -> UiFieldBehavior {
        let _ = direction;
        main.never()
    }

    /// `UIKit.UIFieldBehavior.noiseField(smoothness:animationSpeed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "noiseField(smoothness:animationSpeed:)")
    )]
    pub fn noise_field(main: MainThread, smoothness: f64, speed: f64) -> UiFieldBehavior {
        let _ = (smoothness, speed);
        main.never()
    }

    /// `UIKit.UIFieldBehavior.turbulenceField(smoothness:animationSpeed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "turbulenceField(smoothness:animationSpeed:)")
    )]
    pub fn turbulence_field(main: MainThread, smoothness: f64, speed: f64) -> UiFieldBehavior {
        let _ = (smoothness, speed);
        main.never()
    }

    /// `UIKit.UIFieldBehavior.springField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "springField()"))]
    pub fn spring_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }

    /// `UIKit.UIFieldBehavior.electricField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "electricField()"))]
    pub fn electric_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }

    /// `UIKit.UIFieldBehavior.magneticField()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "magneticField()"))]
    pub fn magnetic_field(main: MainThread) -> UiFieldBehavior {
        main.never()
    }
}

/// `UIKit.UIFindInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFindInteraction", main_actor)
)]
pub struct UiFindInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFindInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFindInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFindInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFindInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFindInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFindInteraction {
    /// `UIKit.UIFindInteraction.isFindNavigatorVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFindNavigatorVisible"))]
    pub fn is_find_navigator_visible(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.activeFindSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activeFindSession"))]
    pub fn active_find_session(&self) -> Option<UiFindSession> {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.searchText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchText"))]
    pub fn search_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFindInteraction.searchText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchText", set))]
    pub fn set_search_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.replacementText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "replacementText"))]
    pub fn replacement_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFindInteraction.replacementText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "replacementText", set))]
    pub fn set_replacement_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiFindInteractionDelegate> {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.init(sessionDelegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(sessionDelegate:)"))]
    pub fn with_session_delegate(
        main: MainThread,
        session_delegate: &AnyUiFindInteractionDelegate,
    ) -> UiFindInteraction {
        let _ = session_delegate;
        main.never()
    }

    /// `UIKit.UIFindInteraction.presentFindNavigator(showingReplace:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentFindNavigator(showingReplace:)")
    )]
    pub fn present_find_navigator(&self, showing_replace: bool) {
        let _ = showing_replace;
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.dismissFindNavigator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissFindNavigator()"))]
    pub fn dismiss_find_navigator(&self) {
        match self.absent {}
    }
}

impl UiFindInteraction {
    /// `UIKit.UIFindInteraction.findNext()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "findNext()"))]
    pub fn find_next(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.findPrevious()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "findPrevious()"))]
    pub fn find_previous(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.updateResultCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateResultCount()"))]
    pub fn update_result_count(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}
