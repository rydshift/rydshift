// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Transaction {
    /// `SwiftUICore.Transaction.dismissBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dismissBehavior", module = "SwiftUI")
    )]
    pub fn dismiss_behavior(&self) -> DismissBehavior {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Transaction.dismissBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dismissBehavior", set, module = "SwiftUI")
    )]
    pub fn set_dismiss_behavior(&mut self, value: &DismissBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Transaction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Transaction {
        platform.never()
    }

    /// `SwiftUICore.Transaction.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Transaction.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Transaction.scrollTargetAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollTargetAnchor"))]
    pub fn scroll_target_anchor(&self) -> Option<UnitPoint> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Transaction.scrollTargetAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollTargetAnchor", set))]
    pub fn set_scroll_target_anchor(&mut self, value: Option<&UnitPoint>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Transaction.scrollPositionUpdatePreservesVelocity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollPositionUpdatePreservesVelocity")
    )]
    pub fn scroll_position_update_preserves_velocity(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Transaction.scrollPositionUpdatePreservesVelocity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollPositionUpdatePreservesVelocity", set)
    )]
    pub fn set_scroll_position_update_preserves_velocity(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Transaction.scrollContentOffsetAdjustmentBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollContentOffsetAdjustmentBehavior")
    )]
    pub fn scroll_content_offset_adjustment_behavior(
        &self,
    ) -> ScrollContentOffsetAdjustmentBehavior {
        match self.absent {}
    }
}

impl Transaction {
    /// Sets `SwiftUICore.Transaction.scrollContentOffsetAdjustmentBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollContentOffsetAdjustmentBehavior", set)
    )]
    pub fn set_scroll_content_offset_adjustment_behavior(
        &mut self,
        value: &ScrollContentOffsetAdjustmentBehavior,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Transaction.init(animation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(animation:)"))]
    pub fn with_animation(platform: Platform, animation: Option<&Animation>) -> Transaction {
        let _ = animation;
        platform.never()
    }

    /// `SwiftUICore.Transaction.animation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animation"))]
    pub fn animation(&self) -> Option<Animation> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Transaction.animation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animation", set))]
    pub fn set_animation(&mut self, value: Option<&Animation>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Transaction.disablesAnimations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disablesAnimations"))]
    pub fn disables_animations(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Transaction.disablesAnimations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disablesAnimations", set))]
    pub fn set_disables_animations(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Transaction.tracksVelocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tracksVelocity"))]
    pub fn tracks_velocity(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Transaction.tracksVelocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tracksVelocity", set))]
    pub fn set_tracks_velocity(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.TransitionPhase`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.TransitionPhase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TransitionPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "willAppear"))]
    WillAppear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "identity"))]
    Identity,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "didDisappear"))]
    DidDisappear,
}

/// `SwiftUICore.TransitionProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.TransitionProperties")
)]
pub struct TransitionProperties {
    pub(crate) absent: Absent,
}

impl Clone for TransitionProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TransitionProperties {
    /// `SwiftUICore.TransitionProperties.init(hasMotion:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(hasMotion:)"))]
    pub fn with_has_motion(platform: Platform, has_motion: bool) -> TransitionProperties {
        let _ = has_motion;
        platform.never()
    }

    /// `SwiftUICore.TransitionProperties.hasMotion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasMotion"))]
    pub fn has_motion(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.TransitionProperties.hasMotion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasMotion", set))]
    pub fn set_has_motion(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.TypesettingLanguage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.TypesettingLanguage")
)]
pub struct TypesettingLanguage {
    pub(crate) absent: Absent,
}

impl Clone for TypesettingLanguage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
