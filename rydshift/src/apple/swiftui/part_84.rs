// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `SwiftUI.ScrollBounceBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollBounceBehavior")
)]
pub struct ScrollBounceBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ScrollBounceBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollBounceBehavior {
    /// `SwiftUI.ScrollBounceBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ScrollBounceBehavior {
        platform.never()
    }

    /// `SwiftUI.ScrollBounceBehavior.always`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "always"))]
    pub fn always(platform: Platform) -> ScrollBounceBehavior {
        platform.never()
    }

    /// `SwiftUI.ScrollBounceBehavior.basedOnSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "basedOnSize"))]
    pub fn based_on_size(platform: Platform) -> ScrollBounceBehavior {
        platform.never()
    }
}

/// `SwiftUICore.ScrollContentOffsetAdjustmentBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ScrollContentOffsetAdjustmentBehavior")
)]
pub struct ScrollContentOffsetAdjustmentBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ScrollContentOffsetAdjustmentBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollContentOffsetAdjustmentBehavior {
    /// `SwiftUICore.ScrollContentOffsetAdjustmentBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ScrollContentOffsetAdjustmentBehavior {
        platform.never()
    }

    /// `SwiftUICore.ScrollContentOffsetAdjustmentBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> ScrollContentOffsetAdjustmentBehavior {
        platform.never()
    }
}

/// `SwiftUI.ScrollDismissesKeyboardMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollDismissesKeyboardMode")
)]
pub struct ScrollDismissesKeyboardMode {
    pub(crate) absent: Absent,
}

impl Clone for ScrollDismissesKeyboardMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollDismissesKeyboardMode {
    /// `SwiftUI.ScrollDismissesKeyboardMode.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ScrollDismissesKeyboardMode {
        platform.never()
    }

    /// `SwiftUI.ScrollDismissesKeyboardMode.immediately`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "immediately"))]
    pub fn immediately(platform: Platform) -> ScrollDismissesKeyboardMode {
        platform.never()
    }

    /// `SwiftUI.ScrollDismissesKeyboardMode.interactively`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interactively"))]
    pub fn interactively(platform: Platform) -> ScrollDismissesKeyboardMode {
        platform.never()
    }

    /// `SwiftUI.ScrollDismissesKeyboardMode.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> ScrollDismissesKeyboardMode {
        platform.never()
    }

    /// `SwiftUI.ScrollDismissesKeyboardMode.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "hashValue",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn hash_value(&self, since: SinceMacos15_2Ios18_2Catalyst18_2) -> isize {
        let _ = since;
        match self.absent {}
    }
}
