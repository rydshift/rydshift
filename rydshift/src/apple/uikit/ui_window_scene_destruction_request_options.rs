// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIWindowSceneDestructionRequestOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowSceneDestructionRequestOptions", main_actor)
)]
pub struct UiWindowSceneDestructionRequestOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneDestructionRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneDestructionRequestOptions {
    /// The value as a `UIKit.UISceneDestructionRequestOptions`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scene_destruction_request_options(&self) -> UiSceneDestructionRequestOptions {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowSceneDestructionRequestOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneDestructionRequestOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneDestructionRequestOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindowSceneDestructionRequestOptions {
    /// `UIKit.UIWindowSceneDestructionRequestOptions.windowDismissalAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowDismissalAnimation"))]
    pub fn window_dismissal_animation(&self) -> UiWindowSceneDismissalAnimation {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowSceneDestructionRequestOptions.windowDismissalAnimation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "windowDismissalAnimation", set)
    )]
    pub fn set_window_dismissal_animation(&self, value: UiWindowSceneDismissalAnimation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowSceneDestructionRequestOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneDestructionRequestOptions {
        main.never()
    }
}

/// `UIKit.UIWindowScene.DismissalAnimation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIWindowScene.DismissalAnimation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiWindowSceneDismissalAnimation(pub isize);

impl UiWindowSceneDismissalAnimation {
    /// `UIKit.UIWindowScene.DismissalAnimation.standard`.
    pub const STANDARD: UiWindowSceneDismissalAnimation = UiWindowSceneDismissalAnimation(1);

    /// `UIKit.UIWindowScene.DismissalAnimation.commit`.
    pub const COMMIT: UiWindowSceneDismissalAnimation = UiWindowSceneDismissalAnimation(2);

    /// `UIKit.UIWindowScene.DismissalAnimation.decline`.
    pub const DECLINE: UiWindowSceneDismissalAnimation = UiWindowSceneDismissalAnimation(3);
}

/// `UIKit.UIWindowSceneDragInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowSceneDragInteraction", main_actor)
)]
pub struct UiWindowSceneDragInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneDragInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneDragInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowSceneDragInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneDragInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneDragInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindowSceneDragInteraction {
    /// `UIKit.UIWindowSceneDragInteraction.gestureForFailureRelationships`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "gestureForFailureRelationships", available = "iOS 18.0")
    )]
    pub fn gesture_for_failure_relationships(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// `UIKit.UIWindowSceneDragInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneDragInteraction {
        main.never()
    }

    /// `UIKit.UIWindowSceneDragInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIWindowSceneDragInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIWindowSceneDragInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UIWindowScene.Geometry`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene.Geometry", main_actor)
)]
pub struct UiWindowSceneGeometry {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneGeometry {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneGeometry {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowScene.Geometry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneGeometry> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneGeometry) -> bool {
        let _ = other;
        match self.absent {}
    }
}
