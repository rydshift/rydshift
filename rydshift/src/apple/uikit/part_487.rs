// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiWindowSceneGeometry {
    /// `UIKit.UIWindowScene.Geometry.interfaceOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interfaceOrientation"))]
    pub fn interface_orientation(&self) -> UiInterfaceOrientation {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.Geometry.isInterfaceOrientationLocked`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isInterfaceOrientationLocked",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn is_interface_orientation_locked(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.Geometry.isInteractivelyResizing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isInteractivelyResizing",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn is_interactively_resizing(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.Geometry.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneGeometry {
        main.never()
    }
}

/// `UIKit.UIWindowScene.GeometryPreferences`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene.GeometryPreferences", main_actor)
)]
pub struct UiWindowSceneGeometryPreferences {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneGeometryPreferences {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneGeometryPreferences {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowScene.GeometryPreferences`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneGeometryPreferences> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneGeometryPreferences) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindowSceneGeometryPreferences {
    /// `UIKit.UIWindowScene.GeometryPreferences.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneGeometryPreferences {
        main.never()
    }
}

/// `UIKit.UIWindowScene.GeometryPreferences.iOS`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene.GeometryPreferences.iOS", main_actor)
)]
pub struct UiWindowSceneGeometryPreferencesIOs {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneGeometryPreferencesIOs {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneGeometryPreferencesIOs {
    /// The value as a `UIKit.UIWindowScene.GeometryPreferences`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_window_scene_geometry_preferences(&self) -> UiWindowSceneGeometryPreferences {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowScene.GeometryPreferences.iOS`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneGeometryPreferencesIOs> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneGeometryPreferencesIOs) -> bool {
        let _ = other;
        match self.absent {}
    }
}
