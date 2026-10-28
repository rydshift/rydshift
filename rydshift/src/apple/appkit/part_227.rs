// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutConstraintFormatOptions {
    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllLeft`.
    pub const ALIGN_ALL_LEFT: NsLayoutConstraintFormatOptions = NsLayoutConstraintFormatOptions(2);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllRight`.
    pub const ALIGN_ALL_RIGHT: NsLayoutConstraintFormatOptions = NsLayoutConstraintFormatOptions(4);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllTop`.
    pub const ALIGN_ALL_TOP: NsLayoutConstraintFormatOptions = NsLayoutConstraintFormatOptions(8);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllBottom`.
    pub const ALIGN_ALL_BOTTOM: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(16);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllLeading`.
    pub const ALIGN_ALL_LEADING: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(32);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllTrailing`.
    pub const ALIGN_ALL_TRAILING: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(64);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllCenterX`.
    pub const ALIGN_ALL_CENTER_X: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(512);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllCenterY`.
    pub const ALIGN_ALL_CENTER_Y: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(1024);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllLastBaseline`.
    pub const ALIGN_ALL_LAST_BASELINE: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(2048);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignAllFirstBaseline`.
    pub const ALIGN_ALL_FIRST_BASELINE: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(4096);

    /// `AppKit.NSLayoutConstraint.FormatOptions.alignmentMask`.
    pub const ALIGNMENT_MASK: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(65535);

    /// `AppKit.NSLayoutConstraint.FormatOptions.directionLeadingToTrailing`.
    pub const DIRECTION_LEADING_TO_TRAILING: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(0);

    /// `AppKit.NSLayoutConstraint.FormatOptions.directionLeftToRight`.
    pub const DIRECTION_LEFT_TO_RIGHT: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(65536);

    /// `AppKit.NSLayoutConstraint.FormatOptions.directionRightToLeft`.
    pub const DIRECTION_RIGHT_TO_LEFT: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(131072);

    /// `AppKit.NSLayoutConstraint.FormatOptions.directionMask`.
    pub const DIRECTION_MASK: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(196608);
}

/// `AppKit.NSLayoutConstraint.Orientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSLayoutConstraint.Orientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutConstraintOrientation(pub isize);

impl NsLayoutConstraintOrientation {
    /// `AppKit.NSLayoutConstraint.Orientation.horizontal`.
    pub const HORIZONTAL: NsLayoutConstraintOrientation = NsLayoutConstraintOrientation(0);

    /// `AppKit.NSLayoutConstraint.Orientation.vertical`.
    pub const VERTICAL: NsLayoutConstraintOrientation = NsLayoutConstraintOrientation(1);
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
    rydshift_tool::apple(raw = "AppKit.NSLayoutConstraint.Relation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutConstraintRelation(pub isize);

impl NsLayoutConstraintRelation {
    /// `AppKit.NSLayoutConstraint.Relation.lessThanOrEqual`.
    pub const LESS_THAN_OR_EQUAL: NsLayoutConstraintRelation = NsLayoutConstraintRelation(-1);

    /// `AppKit.NSLayoutConstraint.Relation.equal`.
    pub const EQUAL: NsLayoutConstraintRelation = NsLayoutConstraintRelation(0);

    /// `AppKit.NSLayoutConstraint.Relation.greaterThanOrEqual`.
    pub const GREATER_THAN_OR_EQUAL: NsLayoutConstraintRelation = NsLayoutConstraintRelation(1);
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
