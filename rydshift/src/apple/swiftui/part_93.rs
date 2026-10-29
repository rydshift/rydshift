// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PresentationAdaptation {
    /// `SwiftUI.PresentationAdaptation.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }

    /// `SwiftUI.PresentationAdaptation.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }

    /// `SwiftUI.PresentationAdaptation.popover`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "popover"))]
    pub fn popover(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }

    /// `SwiftUI.PresentationAdaptation.sheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sheet"))]
    pub fn sheet(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }

    /// `SwiftUI.PresentationAdaptation.fullScreenCover`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fullScreenCover"))]
    pub fn full_screen_cover(platform: Platform) -> PresentationAdaptation {
        platform.never()
    }
}

/// `SwiftUI.PresentationBackgroundInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PresentationBackgroundInteraction")
)]
pub struct PresentationBackgroundInteraction {
    pub(crate) absent: Absent,
}

impl Clone for PresentationBackgroundInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PresentationBackgroundInteraction {
    /// `SwiftUI.PresentationBackgroundInteraction.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> PresentationBackgroundInteraction {
        platform.never()
    }

    /// `SwiftUI.PresentationBackgroundInteraction.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> PresentationBackgroundInteraction {
        platform.never()
    }

    /// `SwiftUI.PresentationBackgroundInteraction.enabled(upThrough:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "enabled(upThrough:)"))]
    pub fn enabled_up_through(
        platform: Platform,
        detent: &PresentationDetent,
    ) -> PresentationBackgroundInteraction {
        let _ = detent;
        platform.never()
    }

    /// `SwiftUI.PresentationBackgroundInteraction.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> PresentationBackgroundInteraction {
        platform.never()
    }
}

/// `SwiftUI.PresentationContentInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PresentationContentInteraction")
)]
pub struct PresentationContentInteraction {
    pub(crate) absent: Absent,
}

impl Clone for PresentationContentInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PresentationContentInteraction {
    /// `SwiftUI.PresentationContentInteraction.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> PresentationContentInteraction {
        platform.never()
    }

    /// `SwiftUI.PresentationContentInteraction.resizes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "resizes"))]
    pub fn resizes(platform: Platform) -> PresentationContentInteraction {
        platform.never()
    }

    /// `SwiftUI.PresentationContentInteraction.scrolls`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scrolls"))]
    pub fn scrolls(platform: Platform) -> PresentationContentInteraction {
        platform.never()
    }
}

/// `SwiftUI.PresentationDetent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PresentationDetent")
)]
pub struct PresentationDetent {
    pub(crate) absent: Absent,
}

impl Clone for PresentationDetent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PresentationDetent {
    /// `SwiftUI.PresentationDetent.medium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "medium"))]
    pub fn medium(platform: Platform) -> PresentationDetent {
        platform.never()
    }

    /// `SwiftUI.PresentationDetent.large`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "large"))]
    pub fn large(platform: Platform) -> PresentationDetent {
        platform.never()
    }

    /// `SwiftUI.PresentationDetent.fraction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fraction(_:)"))]
    pub fn fraction(platform: Platform, fraction: f64) -> PresentationDetent {
        let _ = fraction;
        platform.never()
    }

    /// `SwiftUI.PresentationDetent.height(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "height(_:)"))]
    pub fn height(platform: Platform, height: f64) -> PresentationDetent {
        let _ = height;
        platform.never()
    }

    /// `SwiftUI.PresentationDetent.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.PresentationDetent.Context`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PresentationDetent.Context")
)]
pub struct PresentationDetentContext {
    pub(crate) absent: Absent,
}

impl Clone for PresentationDetentContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PresentationDetentContext {
    /// `SwiftUI.PresentationDetent.Context.maxDetentValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxDetentValue"))]
    pub fn max_detent_value(&self) -> f64 {
        match self.absent {}
    }
}

/// `SwiftUI.PresentationSizingContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PresentationSizingContext")
)]
pub struct PresentationSizingContext {
    pub(crate) absent: Absent,
}

impl Clone for PresentationSizingContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.PresentationSizingRoot`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PresentationSizingRoot")
)]
pub struct PresentationSizingRoot {
    pub(crate) absent: Absent,
}

impl Clone for PresentationSizingRoot {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
