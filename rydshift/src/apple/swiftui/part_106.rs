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

/// `SwiftUI.ScrollView`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScrollView"))]
pub struct ScrollView<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ScrollView<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ScrollView` to `SwiftUI.View`.
impl<Content: View> View for ScrollView<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> ScrollView<Content> {
    /// `SwiftUI.ScrollView.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> Content {
        match self.absent {}
    }

    /// Sets `SwiftUI.ScrollView.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content", set))]
    pub fn set_content(&mut self, value: Content) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ScrollView.axes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "axes"))]
    pub fn axes(&self) -> AxisSet {
        match self.absent {}
    }

    /// Sets `SwiftUI.ScrollView.axes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "axes", set))]
    pub fn set_axes(&mut self, value: &AxisSet) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ScrollView.showsIndicators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsIndicators"))]
    pub fn shows_indicators(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.ScrollView.showsIndicators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsIndicators", set))]
    pub fn set_shows_indicators(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ScrollView.init(_:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:content:)", builder = "content")
    )]
    pub fn with_content(
        platform: Platform,
        axes: &AxisSet,
        content: Content,
    ) -> ScrollView<Content> {
        let _ = (axes, content);
        platform.never()
    }
}
