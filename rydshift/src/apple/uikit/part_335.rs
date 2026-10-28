// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSegmentedControl {
    /// `UIKit.UISegmentedControl.imageForSegment(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "imageForSegment(at:)"))]
    pub fn image_for_segment(&self, segment: isize) -> Option<UiImage> {
        let _ = segment;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setWidth(_:forSegmentAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWidth(_:forSegmentAt:)"))]
    pub fn set_width(&self, width: f64, segment: isize) {
        let _ = (width, segment);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.widthForSegment(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "widthForSegment(at:)"))]
    pub fn width_for_segment(&self, segment: isize) -> f64 {
        let _ = segment;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setContentOffset(_:forSegmentAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setContentOffset(_:forSegmentAt:)")
    )]
    pub fn set_content_offset(&self, offset: CgSize, segment: isize) {
        let _ = (offset, segment);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.contentOffsetForSegment(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentOffsetForSegment(at:)")
    )]
    pub fn content_offset_for_segment(&self, segment: isize) -> CgSize {
        let _ = segment;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setEnabled(_:forSegmentAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEnabled(_:forSegmentAt:)"))]
    pub fn set_enabled(&self, enabled: bool, segment: isize) {
        let _ = (enabled, segment);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.isEnabledForSegment(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEnabledForSegment(at:)"))]
    pub fn is_enabled_for_segment(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.selectedSegmentIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegmentIndex"))]
    pub fn selected_segment_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UISegmentedControl.selectedSegmentIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegmentIndex", set))]
    pub fn set_selected_segment_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.selectedSegmentTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegmentTintColor"))]
    pub fn selected_segment_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }
}

impl UiSegmentedControl {
    /// Sets `UIKit.UISegmentedControl.selectedSegmentTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedSegmentTintColor", set)
    )]
    pub fn set_selected_segment_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setBackgroundImage(_:for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackgroundImage(_:for:barMetrics:)")
    )]
    pub fn set_background_image(
        &self,
        background_image: Option<&UiImage>,
        state: UiControlState,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.backgroundImage(for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backgroundImage(for:barMetrics:)")
    )]
    pub fn background_image(
        &self,
        state: UiControlState,
        bar_metrics: UiBarMetrics,
    ) -> Option<UiImage> {
        let _ = (state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setDividerImage(_:forLeftSegmentState:rightSegmentState:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setDividerImage(_:forLeftSegmentState:rightSegmentState:barMetrics:)"
        )
    )]
    pub fn set_divider_image(
        &self,
        divider_image: Option<&UiImage>,
        left_state: UiControlState,
        right_state: UiControlState,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (divider_image, left_state, right_state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.dividerImage(forLeftSegmentState:rightSegmentState:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "dividerImage(forLeftSegmentState:rightSegmentState:barMetrics:)"
        )
    )]
    pub fn divider_image(
        &self,
        left_state: UiControlState,
        right_state: UiControlState,
        bar_metrics: UiBarMetrics,
    ) -> Option<UiImage> {
        let _ = (left_state, right_state, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.setContentPositionAdjustment(_:forSegmentType:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setContentPositionAdjustment(_:forSegmentType:barMetrics:)"
        )
    )]
    pub fn set_content_position_adjustment(
        &self,
        adjustment: UiOffset,
        left_center_right_or_alone: UiSegmentedControlSegment,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (adjustment, left_center_right_or_alone, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.contentPositionAdjustment(forSegmentType:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contentPositionAdjustment(forSegmentType:barMetrics:)")
    )]
    pub fn content_position_adjustment(
        &self,
        left_center_right_or_alone: UiSegmentedControlSegment,
        bar_metrics: UiBarMetrics,
    ) -> UiOffset {
        let _ = (left_center_right_or_alone, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UISegmentedControl.noSegment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "noSegment"))]
    pub fn no_segment(main: MainThread) -> isize {
        main.never()
    }

    /// `UIKit.UISegmentedControl.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiSegmentedControl {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UISegmentedControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSegmentedControl {
        main.never()
    }
}

impl UiSegmentedControl {
    /// `UIKit.UISegmentedControl.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISegmentedControl.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UISegmentedControl.Segment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISegmentedControl.Segment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSegmentedControlSegment(pub isize);

impl UiSegmentedControlSegment {
    /// `UIKit.UISegmentedControl.Segment.any`.
    pub const ANY: UiSegmentedControlSegment = UiSegmentedControlSegment(0);

    /// `UIKit.UISegmentedControl.Segment.left`.
    pub const LEFT: UiSegmentedControlSegment = UiSegmentedControlSegment(1);

    /// `UIKit.UISegmentedControl.Segment.center`.
    pub const CENTER: UiSegmentedControlSegment = UiSegmentedControlSegment(2);

    /// `UIKit.UISegmentedControl.Segment.right`.
    pub const RIGHT: UiSegmentedControlSegment = UiSegmentedControlSegment(3);

    /// `UIKit.UISegmentedControl.Segment.alone`.
    pub const ALONE: UiSegmentedControlSegment = UiSegmentedControlSegment(4);
}
