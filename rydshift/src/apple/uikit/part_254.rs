// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiScrollView {
    /// `UIKit.UIScrollView.isScrollEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isScrollEnabled"))]
    pub fn is_scroll_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.isScrollEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isScrollEnabled", set))]
    pub fn set_is_scroll_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.transfersHorizontalScrollingToParent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "transfersHorizontalScrollingToParent")
    )]
    pub fn transfers_horizontal_scrolling_to_parent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.transfersHorizontalScrollingToParent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "transfersHorizontalScrollingToParent", set)
    )]
    pub fn set_transfers_horizontal_scrolling_to_parent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.transfersVerticalScrollingToParent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "transfersVerticalScrollingToParent")
    )]
    pub fn transfers_vertical_scrolling_to_parent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.transfersVerticalScrollingToParent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "transfersVerticalScrollingToParent", set)
    )]
    pub fn set_transfers_vertical_scrolling_to_parent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.showsVerticalScrollIndicator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsVerticalScrollIndicator")
    )]
    pub fn shows_vertical_scroll_indicator(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.showsVerticalScrollIndicator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsVerticalScrollIndicator", set)
    )]
    pub fn set_shows_vertical_scroll_indicator(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.showsHorizontalScrollIndicator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsHorizontalScrollIndicator")
    )]
    pub fn shows_horizontal_scroll_indicator(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.showsHorizontalScrollIndicator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsHorizontalScrollIndicator", set)
    )]
    pub fn set_shows_horizontal_scroll_indicator(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiScrollView {
    /// `UIKit.UIScrollView.indicatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indicatorStyle"))]
    pub fn indicator_style(&self) -> UiScrollViewIndicatorStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.indicatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indicatorStyle", set))]
    pub fn set_indicator_style(&self, value: UiScrollViewIndicatorStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.verticalScrollIndicatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollIndicatorInsets")
    )]
    pub fn vertical_scroll_indicator_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.verticalScrollIndicatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollIndicatorInsets", set)
    )]
    pub fn set_vertical_scroll_indicator_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.horizontalScrollIndicatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollIndicatorInsets")
    )]
    pub fn horizontal_scroll_indicator_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.horizontalScrollIndicatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollIndicatorInsets", set)
    )]
    pub fn set_horizontal_scroll_indicator_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.scrollIndicatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollIndicatorInsets", set)
    )]
    pub fn set_scroll_indicator_insets(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.decelerationRate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decelerationRate"))]
    pub fn deceleration_rate(&self) -> UiScrollViewDecelerationRate {
        match self.absent {}
    }

    /// Sets `UIKit.UIScrollView.decelerationRate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decelerationRate", set))]
    pub fn set_deceleration_rate(&self, value: &UiScrollViewDecelerationRate) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.indexDisplayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexDisplayMode"))]
    pub fn index_display_mode(&self) -> UiScrollViewIndexDisplayMode {
        match self.absent {}
    }
}

impl UiScrollView {
    /// Sets `UIKit.UIScrollView.indexDisplayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexDisplayMode", set))]
    pub fn set_index_display_mode(&self, value: UiScrollViewIndexDisplayMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.setContentOffset(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentOffset(_:animated:)")
    )]
    pub fn set_content_offset_animated(&self, content_offset: CgPoint, animated: bool) {
        let _ = (content_offset, animated);
        match self.absent {}
    }

    /// `UIKit.UIScrollView.scrollRectToVisible(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollRectToVisible(_:animated:)")
    )]
    pub fn scroll_rect_to_visible(&self, rect: CgRect, animated: bool) {
        let _ = (rect, animated);
        match self.absent {}
    }

    /// `UIKit.UIScrollView.flashScrollIndicators()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flashScrollIndicators()"))]
    pub fn flash_scroll_indicators(&self) {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.withScrollIndicatorsShown(forContentOffsetChanges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "withScrollIndicatorsShown(forContentOffsetChanges:)",
            callback = "during"
        )
    )]
    pub fn with_scroll_indicators_shown(&self, changes: Box<dyn FnMut()>) {
        let _ = changes;
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isTracking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTracking"))]
    pub fn is_tracking(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isDragging`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDragging"))]
    pub fn is_dragging(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isDecelerating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDecelerating"))]
    pub fn is_decelerating(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.isScrollAnimating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isScrollAnimating"))]
    pub fn is_scroll_animating(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScrollView.delaysContentTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysContentTouches"))]
    pub fn delays_content_touches(&self) -> bool {
        match self.absent {}
    }
}
