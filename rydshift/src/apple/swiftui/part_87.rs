// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ScrollTransitionConfiguration {
    /// `SwiftUI.ScrollTransitionConfiguration.animated(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "animated(_:)"))]
    pub fn animated_animation(
        platform: Platform,
        animation: &Animation,
    ) -> ScrollTransitionConfiguration {
        let _ = animation;
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.animated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "animated"))]
    pub fn animated(platform: Platform) -> ScrollTransitionConfiguration {
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.interactive(timingCurve:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "interactive(timingCurve:)")
    )]
    pub fn interactive_timing_curve(
        platform: Platform,
        timing_curve: &UnitCurve,
    ) -> ScrollTransitionConfiguration {
        let _ = timing_curve;
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.interactive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interactive"))]
    pub fn interactive(platform: Platform) -> ScrollTransitionConfiguration {
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identity"))]
    pub fn identity(platform: Platform) -> ScrollTransitionConfiguration {
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.animation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animation(_:)"))]
    pub fn animation(&self, animation: &Animation) -> ScrollTransitionConfiguration {
        let _ = animation;
        match self.absent {}
    }

    /// `SwiftUI.ScrollTransitionConfiguration.threshold(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "threshold(_:)"))]
    pub fn threshold(
        &self,
        threshold: &ScrollTransitionConfigurationThreshold,
    ) -> ScrollTransitionConfiguration {
        let _ = threshold;
        match self.absent {}
    }
}

/// `SwiftUI.ScrollTransitionConfiguration.Threshold`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollTransitionConfiguration.Threshold")
)]
pub struct ScrollTransitionConfigurationThreshold {
    pub(crate) absent: Absent,
}

impl Clone for ScrollTransitionConfigurationThreshold {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollTransitionConfigurationThreshold {
    /// `SwiftUI.ScrollTransitionConfiguration.Threshold.visible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visible"))]
    pub fn visible(platform: Platform) -> ScrollTransitionConfigurationThreshold {
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.Threshold.hidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hidden"))]
    pub fn hidden(platform: Platform) -> ScrollTransitionConfigurationThreshold {
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.Threshold.centered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "centered"))]
    pub fn centered(platform: Platform) -> ScrollTransitionConfigurationThreshold {
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.Threshold.visible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "visible(_:)"))]
    pub fn visible_f64(platform: Platform, amount: f64) -> ScrollTransitionConfigurationThreshold {
        let _ = amount;
        platform.never()
    }

    /// `SwiftUI.ScrollTransitionConfiguration.Threshold.interpolated(towards:amount:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interpolated(towards:amount:)")
    )]
    pub fn interpolated(
        &self,
        other: &ScrollTransitionConfigurationThreshold,
        amount: f64,
    ) -> ScrollTransitionConfigurationThreshold {
        let _ = (other, amount);
        match self.absent {}
    }

    /// `SwiftUI.ScrollTransitionConfiguration.Threshold.inset(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inset(by:)"))]
    pub fn inset(&self, distance: f64) -> ScrollTransitionConfigurationThreshold {
        let _ = distance;
        match self.absent {}
    }
}

/// `SwiftUI.ScrollTransitionPhase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.ScrollTransitionPhase")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollTransitionPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topLeading"))]
    TopLeading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "identity"))]
    Identity,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomTrailing"))]
    BottomTrailing,
}

/// `SwiftUI.ScrollViewProxy`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScrollViewProxy"))]
pub struct ScrollViewProxy {
    pub(crate) absent: Absent,
}

impl Clone for ScrollViewProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SearchFieldPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchFieldPlacement")
)]
pub struct SearchFieldPlacement {
    pub(crate) absent: Absent,
}

impl Clone for SearchFieldPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchFieldPlacement {
    /// `SwiftUI.SearchFieldPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toolbar"))]
    pub fn toolbar(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.toolbarPrincipal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toolbarPrincipal"))]
    pub fn toolbar_principal(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebar"))]
    pub fn sidebar(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.navigationBarDrawer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "navigationBarDrawer",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn navigation_bar_drawer(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.navigationBarDrawer(displayMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "navigationBarDrawer(displayMode:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn navigation_bar_drawer_display_mode(
        platform: Platform,
        display_mode: &SearchFieldPlacementNavigationBarDrawerDisplayMode,
    ) -> SearchFieldPlacement {
        let _ = display_mode;
        platform.never()
    }
}
