// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutConstraintFormatOptions {
    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllLeft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignAllLeft"))]
    pub fn align_all_left(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllRight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignAllRight"))]
    pub fn align_all_right(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllTop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignAllTop"))]
    pub fn align_all_top(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllBottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignAllBottom"))]
    pub fn align_all_bottom(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignAllLeading"))]
    pub fn align_all_leading(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignAllTrailing"))]
    pub fn align_all_trailing(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllCenterX`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignAllCenterX"))]
    pub fn align_all_center_x(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllCenterY`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignAllCenterY"))]
    pub fn align_all_center_y(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllLastBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllLastBaseline")
    )]
    pub fn align_all_last_baseline(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllFirstBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllFirstBaseline")
    )]
    pub fn align_all_first_baseline(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }
}

impl NsLayoutConstraintFormatOptions {
    /// `AppKit.NSLayoutConstraint.FormatOptions.alignmentMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignmentMask"))]
    pub fn alignment_mask(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.directionLeadingToTrailing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "directionLeadingToTrailing")
    )]
    pub fn direction_leading_to_trailing(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.directionLeftToRight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "directionLeftToRight")
    )]
    pub fn direction_left_to_right(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.directionRightToLeft`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "directionRightToLeft")
    )]
    pub fn direction_right_to_left(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.FormatOptions.directionMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "directionMask"))]
    pub fn direction_mask(platform: Platform) -> NsLayoutConstraintFormatOptions {
        platform.never()
    }
}

/// `AppKit.NSLayoutConstraint.Orientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSLayoutConstraint.Orientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLayoutConstraintOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}

/// `AppKit.NSLayoutConstraint.Priority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSLayoutConstraint.Priority")
)]
pub struct NsLayoutConstraintPriority {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutConstraintPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutConstraintPriority {
    /// `AppKit.NSLayoutConstraint.Priority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f32) -> NsLayoutConstraintPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.Priority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f32) -> NsLayoutConstraintPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.Priority.required`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "required"))]
    pub fn required(platform: Platform) -> NsLayoutConstraintPriority {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.Priority.defaultHigh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultHigh"))]
    pub fn default_high(platform: Platform) -> NsLayoutConstraintPriority {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.Priority.dragThatCanResizeWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dragThatCanResizeWindow")
    )]
    pub fn drag_that_can_resize_window(platform: Platform) -> NsLayoutConstraintPriority {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.Priority.windowSizeStayPut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowSizeStayPut"))]
    pub fn window_size_stay_put(platform: Platform) -> NsLayoutConstraintPriority {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.Priority.dragThatCannotResizeWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dragThatCannotResizeWindow")
    )]
    pub fn drag_that_cannot_resize_window(platform: Platform) -> NsLayoutConstraintPriority {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.Priority.defaultLow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultLow"))]
    pub fn default_low(platform: Platform) -> NsLayoutConstraintPriority {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.Priority.fittingSizeCompression`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fittingSizeCompression")
    )]
    pub fn fitting_size_compression(platform: Platform) -> NsLayoutConstraintPriority {
        platform.never()
    }
}

/// `AppKit.NSLayoutConstraint.Relation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSLayoutConstraint.Relation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLayoutConstraintRelation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lessThanOrEqual"))]
    LessThanOrEqual,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "equal"))]
    Equal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "greaterThanOrEqual"))]
    GreaterThanOrEqual,
}

/// `AppKit.NSLayoutDimension`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutDimension"))]
pub struct NsLayoutDimension {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutDimension {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutDimension {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutDimension) -> bool {
        let _ = other;
        match self.absent {}
    }
}
