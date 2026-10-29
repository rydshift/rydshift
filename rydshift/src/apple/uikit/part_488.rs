// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiWindowSceneGeometryPreferencesMac {
    /// `UIKit.UIWindowScene.GeometryPreferences.Mac.systemFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemFrame"))]
    pub fn system_frame(&self) -> Option<CgRect> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.GeometryPreferences.Mac.systemFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemFrame", set))]
    pub fn set_system_frame(&self, value: Option<CgRect>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.GeometryPreferences.Mac.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneGeometryPreferencesMac {
        main.never()
    }

    /// `UIKit.UIWindowScene.GeometryPreferences.Mac.init(systemFrame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(systemFrame:)"))]
    pub fn with_system_frame(
        main: MainThread,
        system_frame: CgRect,
    ) -> UiWindowSceneGeometryPreferencesMac {
        let _ = system_frame;
        main.never()
    }
}

/// `UIKit.UIWindowSceneProminentPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIWindowSceneProminentPlacement")
)]
pub struct UiWindowSceneProminentPlacement {
    pub(crate) absent: Absent,
}

impl Clone for UiWindowSceneProminentPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiWindowSceneProminentPlacement {
    /// `UIKit.UIWindowSceneProminentPlacement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiWindowSceneProminentPlacement {
        platform.never()
    }

    /// `UIKit.UIWindowSceneProminentPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `UIKit.UIWindowSceneStandardPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIWindowSceneStandardPlacement")
)]
pub struct UiWindowSceneStandardPlacement {
    pub(crate) absent: Absent,
}

impl Clone for UiWindowSceneStandardPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiWindowSceneStandardPlacement {
    /// `UIKit.UIWindowSceneStandardPlacement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiWindowSceneStandardPlacement {
        platform.never()
    }

    /// `UIKit.UIWindowSceneStandardPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `UIKit.UIWritingToolsBehavior`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIWritingToolsBehavior"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiWritingToolsBehavior(pub isize);

impl UiWritingToolsBehavior {
    /// `UIKit.UIWritingToolsBehavior.none`.
    pub const NONE: UiWritingToolsBehavior = UiWritingToolsBehavior(-1);

    /// `UIKit.UIWritingToolsBehavior.default`.
    pub const DEFAULT: UiWritingToolsBehavior = UiWritingToolsBehavior(0);

    /// `UIKit.UIWritingToolsBehavior.complete`.
    pub const COMPLETE: UiWritingToolsBehavior = UiWritingToolsBehavior(1);

    /// `UIKit.UIWritingToolsBehavior.limited`.
    pub const LIMITED: UiWritingToolsBehavior = UiWritingToolsBehavior(2);
}

/// `UIKit.UIWritingToolsResultOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIWritingToolsResultOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiWritingToolsResultOptions(pub usize);

impl std::ops::BitOr for UiWritingToolsResultOptions {
    type Output = UiWritingToolsResultOptions;

    fn bitor(self, other: UiWritingToolsResultOptions) -> UiWritingToolsResultOptions {
        UiWritingToolsResultOptions(self.0 | other.0)
    }
}
