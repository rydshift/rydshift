// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.SceneBuilder`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SceneBuilder"))]
pub struct SceneBuilder {
    pub(crate) absent: Absent,
}

impl Clone for SceneBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SceneLaunchBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SceneLaunchBehavior", available = "macOS 15.0")
)]
pub struct SceneLaunchBehavior {
    pub(crate) absent: Absent,
}

impl Clone for SceneLaunchBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SceneLaunchBehavior {
    /// `SwiftUI.SceneLaunchBehavior.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", available = "macOS 15.0")
    )]
    pub fn automatic(platform: Platform) -> SceneLaunchBehavior {
        platform.never()
    }

    /// `SwiftUI.SceneLaunchBehavior.presented`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "presented", available = "macOS 15.0")
    )]
    pub fn presented(platform: Platform) -> SceneLaunchBehavior {
        platform.never()
    }

    /// `SwiftUI.SceneLaunchBehavior.suppressed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "suppressed", available = "macOS 15.0")
    )]
    pub fn suppressed(platform: Platform) -> SceneLaunchBehavior {
        platform.never()
    }
}

/// `SwiftUI.ScenePadding`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScenePadding"))]
pub struct ScenePadding {
    pub(crate) absent: Absent,
}

impl Clone for ScenePadding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScenePadding {
    /// `SwiftUI.ScenePadding.minimum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "minimum"))]
    pub fn minimum(platform: Platform) -> ScenePadding {
        platform.never()
    }
}

/// `SwiftUI.ScenePhase`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.ScenePhase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScenePhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "background"))]
    Background,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "active"))]
    Active,
}

/// `SwiftUI.SceneRestorationBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SceneRestorationBehavior")
)]
pub struct SceneRestorationBehavior {
    pub(crate) absent: Absent,
}

impl Clone for SceneRestorationBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SceneRestorationBehavior {
    /// `SwiftUI.SceneRestorationBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SceneRestorationBehavior {
        platform.never()
    }

    /// `SwiftUI.SceneRestorationBehavior.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disabled", available = "macOS 15.0")
    )]
    pub fn disabled(platform: Platform) -> SceneRestorationBehavior {
        platform.never()
    }
}

/// `SwiftUI.SceneStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SceneStorage"))]
pub struct SceneStorage<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for SceneStorage<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> SceneStorage<Value> {
    /// `SwiftUI.SceneStorage.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> Value
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.SceneStorage.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue", set))]
    pub fn set_wrapped_value(&self, value: Value)
    where
        Value: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SceneStorage.projectedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "projectedValue"))]
    pub fn projected_value(&self) -> Binding<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }
}

/// `SwiftUI.ScrollAnchorRole`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScrollAnchorRole"))]
pub struct ScrollAnchorRole {
    pub(crate) absent: Absent,
}

impl Clone for ScrollAnchorRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollAnchorRole {
    /// `SwiftUI.ScrollAnchorRole.initialOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "initialOffset"))]
    pub fn initial_offset(platform: Platform) -> ScrollAnchorRole {
        platform.never()
    }

    /// `SwiftUI.ScrollAnchorRole.sizeChanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sizeChanges"))]
    pub fn size_changes(platform: Platform) -> ScrollAnchorRole {
        platform.never()
    }

    /// `SwiftUI.ScrollAnchorRole.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignment"))]
    pub fn alignment(platform: Platform) -> ScrollAnchorRole {
        platform.never()
    }

    /// `SwiftUI.ScrollAnchorRole.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
