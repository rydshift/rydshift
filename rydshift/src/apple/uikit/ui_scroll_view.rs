// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIScrollView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScrollView", main_actor)
)]
pub struct UiScrollView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiScrollView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiScrollView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScrollView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScrollView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
