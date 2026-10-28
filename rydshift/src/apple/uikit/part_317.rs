// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiScrollView {
    /// `UIKit.UIScrollView.contentOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffset"))]
    pub fn content_offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffset", set))]
    pub fn set_content_offset(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize", set))]
    pub fn set_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.contentInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInset"))]
    pub fn content_inset(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInset", set))]
    pub fn set_content_inset(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.contentAlignmentPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentAlignmentPoint"))]
    pub fn content_alignment_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentAlignmentPoint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentAlignmentPoint", set)
    )]
    pub fn set_content_alignment_point(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.adjustedContentInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adjustedContentInset"))]
    pub fn adjusted_content_inset(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.adjustedContentInsetDidChange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "adjustedContentInsetDidChange()")
    )]
    pub fn adjusted_content_inset_did_change(&self) {
        match self.absent {}
    }
}

impl UiScrollView {
    /// `UIKit.UIScrollView.contentInsetAdjustmentBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentInsetAdjustmentBehavior")
    )]
    pub fn content_inset_adjustment_behavior(&self) -> UiScrollViewContentInsetAdjustmentBehavior {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.contentInsetAdjustmentBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentInsetAdjustmentBehavior", set)
    )]
    pub fn set_content_inset_adjustment_behavior(
        &self,
        value: UiScrollViewContentInsetAdjustmentBehavior,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.automaticallyAdjustsScrollIndicatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyAdjustsScrollIndicatorInsets")
    )]
    pub fn automatically_adjusts_scroll_indicator_insets(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.automaticallyAdjustsScrollIndicatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyAdjustsScrollIndicatorInsets", set)
    )]
    pub fn set_automatically_adjusts_scroll_indicator_insets(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.contentLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentLayoutGuide"))]
    pub fn content_layout_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.frameLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frameLayoutGuide"))]
    pub fn frame_layout_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiScrollViewDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiScrollViewDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isDirectionalLockEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDirectionalLockEnabled"))]
    pub fn is_directional_lock_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.isDirectionalLockEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDirectionalLockEnabled", set)
    )]
    pub fn set_is_directional_lock_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiScrollView {
    /// `UIKit.UIScrollView.bounces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounces"))]
    pub fn bounces(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.bounces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounces", set))]
    pub fn set_bounces(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.bouncesHorizontally`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bouncesHorizontally"))]
    pub fn bounces_horizontally(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.bouncesHorizontally`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bouncesHorizontally", set))]
    pub fn set_bounces_horizontally(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.bouncesVertically`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bouncesVertically"))]
    pub fn bounces_vertically(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.bouncesVertically`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bouncesVertically", set))]
    pub fn set_bounces_vertically(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.alwaysBounceVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alwaysBounceVertical"))]
    pub fn always_bounce_vertical(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.alwaysBounceVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alwaysBounceVertical", set))]
    pub fn set_always_bounce_vertical(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.alwaysBounceHorizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alwaysBounceHorizontal"))]
    pub fn always_bounce_horizontal(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.alwaysBounceHorizontal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alwaysBounceHorizontal", set)
    )]
    pub fn set_always_bounce_horizontal(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
