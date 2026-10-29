// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Content: View> ToolbarTitleMenu<Content> {
    /// `SwiftUI.ToolbarTitleMenu.init(content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(content:)", builder = "content")
    )]
    pub fn with_content(platform: Platform, content: Content) -> ToolbarTitleMenu<Content> {
        let _ = content;
        platform.never()
    }
}

/// `SwiftUI.TouchBar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TouchBar", available = "macOS 15.0")
)]
pub struct TouchBar<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for TouchBar<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

impl<Content: View> TouchBar<Content> {
    /// `SwiftUI.TouchBar.init(content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(content:)",
            available = "macOS 15.0",
            builder = "content"
        )
    )]
    pub fn with_content(platform: Platform, content: Content) -> TouchBar<Content> {
        let _ = content;
        platform.never()
    }

    /// `SwiftUI.TouchBar.init(id:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(id:content:)",
            available = "macOS 15.0",
            builder = "content"
        )
    )]
    pub fn with_id_content(platform: Platform, id: &str, content: Content) -> TouchBar<Content> {
        let _ = (id, content);
        platform.never()
    }
}

/// `SwiftUI.Transaction`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Transaction"))]
pub struct Transaction {
    pub(crate) absent: Absent,
}

impl Clone for Transaction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Transaction {
    /// `SwiftUI.Transaction.dismissBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dismissBehavior"))]
    pub fn dismiss_behavior(&self) -> DismissBehavior {
        match self.absent {}
    }

    /// Sets `SwiftUI.Transaction.dismissBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dismissBehavior", set))]
    pub fn set_dismiss_behavior(&mut self, value: &DismissBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Transaction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Transaction {
        platform.never()
    }

    /// `SwiftUI.Transaction.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.Transaction.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Transaction.scrollTargetAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollTargetAnchor"))]
    pub fn scroll_target_anchor(&self) -> Option<UnitPoint> {
        match self.absent {}
    }

    /// Sets `SwiftUI.Transaction.scrollTargetAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollTargetAnchor", set))]
    pub fn set_scroll_target_anchor(&mut self, value: Option<&UnitPoint>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Transaction.scrollPositionUpdatePreservesVelocity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollPositionUpdatePreservesVelocity")
    )]
    pub fn scroll_position_update_preserves_velocity(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.Transaction.scrollPositionUpdatePreservesVelocity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollPositionUpdatePreservesVelocity", set)
    )]
    pub fn set_scroll_position_update_preserves_velocity(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Transaction.scrollContentOffsetAdjustmentBehavior`.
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
    /// Sets `SwiftUI.Transaction.scrollContentOffsetAdjustmentBehavior`.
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

    /// `SwiftUI.Transaction.init(animation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(animation:)"))]
    pub fn with_animation(platform: Platform, animation: Option<&Animation>) -> Transaction {
        let _ = animation;
        platform.never()
    }

    /// `SwiftUI.Transaction.animation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animation"))]
    pub fn animation(&self) -> Option<Animation> {
        match self.absent {}
    }

    /// Sets `SwiftUI.Transaction.animation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animation", set))]
    pub fn set_animation(&mut self, value: Option<&Animation>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Transaction.disablesAnimations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disablesAnimations"))]
    pub fn disables_animations(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.Transaction.disablesAnimations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disablesAnimations", set))]
    pub fn set_disables_animations(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Transaction.tracksVelocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tracksVelocity"))]
    pub fn tracks_velocity(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.Transaction.tracksVelocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tracksVelocity", set))]
    pub fn set_tracks_velocity(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.TransitionPhase`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.TransitionPhase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TransitionPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "willAppear"))]
    WillAppear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "identity"))]
    Identity,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "didDisappear"))]
    DidDisappear,
}
