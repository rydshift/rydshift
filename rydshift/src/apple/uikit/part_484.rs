// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiWindowSceneGeometryPreferencesIOs {
    /// `UIKit.UIWindowScene.GeometryPreferences.iOS.interfaceOrientations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interfaceOrientations"))]
    pub fn interface_orientations(&self) -> Option<UiInterfaceOrientationMask> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.GeometryPreferences.iOS.interfaceOrientations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "interfaceOrientations", set)
    )]
    pub fn set_interface_orientations(&self, value: Option<UiInterfaceOrientationMask>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.GeometryPreferences.iOS.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneGeometryPreferencesIOs {
        main.never()
    }

    /// `UIKit.UIWindowScene.GeometryPreferences.iOS.init(interfaceOrientations:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(interfaceOrientations:)"))]
    pub fn with_interface_orientations(
        main: MainThread,
        interface_orientations: UiInterfaceOrientationMask,
    ) -> UiWindowSceneGeometryPreferencesIOs {
        let _ = interface_orientations;
        main.never()
    }
}

/// `UIKit.UIWindowScene.GeometryPreferences.Mac`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene.GeometryPreferences.Mac", main_actor)
)]
pub struct UiWindowSceneGeometryPreferencesMac {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneGeometryPreferencesMac {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneGeometryPreferencesMac {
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

    /// The value, where `object` is a `UIKit.UIWindowScene.GeometryPreferences.Mac`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneGeometryPreferencesMac> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneGeometryPreferencesMac) -> bool {
        let _ = other;
        match self.absent {}
    }
}
