// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSLayoutConstraint.Attribute`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSLayoutConstraint.Attribute")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLayoutConstraintAttribute {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "width"))]
    Width,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "height"))]
    Height,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centerX"))]
    CenterX,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centerY"))]
    CenterY,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lastBaseline"))]
    LastBaseline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "firstBaseline"))]
    FirstBaseline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftMargin"))]
    LeftMargin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightMargin"))]
    RightMargin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topMargin"))]
    TopMargin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomMargin"))]
    BottomMargin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leadingMargin"))]
    LeadingMargin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailingMargin"))]
    TrailingMargin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centerXWithinMargins"))]
    CenterXWithinMargins,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centerYWithinMargins"))]
    CenterYWithinMargins,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notAnAttribute"))]
    NotAnAttribute,
}

/// `UIKit.NSLayoutConstraint.Axis`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSLayoutConstraint.Axis")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLayoutConstraintAxis {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}

/// `UIKit.NSLayoutConstraint.FormatOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.NSLayoutConstraint.FormatOptions")
)]
pub struct NsLayoutConstraintFormatOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutConstraintFormatOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutConstraintFormatOptions {
    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllLeft`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllLeft", main_actor)
    )]
    pub fn align_all_left(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllRight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllRight", main_actor)
    )]
    pub fn align_all_right(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllTop`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllTop", main_actor)
    )]
    pub fn align_all_top(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllBottom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllBottom", main_actor)
    )]
    pub fn align_all_bottom(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllLeading`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllLeading", main_actor)
    )]
    pub fn align_all_leading(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllTrailing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllTrailing", main_actor)
    )]
    pub fn align_all_trailing(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllCenterX`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllCenterX", main_actor)
    )]
    pub fn align_all_center_x(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllCenterY`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllCenterY", main_actor)
    )]
    pub fn align_all_center_y(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllLastBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllLastBaseline", main_actor)
    )]
    pub fn align_all_last_baseline(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllFirstBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignAllFirstBaseline", main_actor)
    )]
    pub fn align_all_first_baseline(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }
}

impl NsLayoutConstraintFormatOptions {
    /// `UIKit.NSLayoutConstraint.FormatOptions.alignmentMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignmentMask", main_actor)
    )]
    pub fn alignment_mask(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.directionLeadingToTrailing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "directionLeadingToTrailing", main_actor)
    )]
    pub fn direction_leading_to_trailing(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.directionLeftToRight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "directionLeftToRight", main_actor)
    )]
    pub fn direction_left_to_right(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.directionRightToLeft`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "directionRightToLeft", main_actor)
    )]
    pub fn direction_right_to_left(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.directionMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "directionMask", main_actor)
    )]
    pub fn direction_mask(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.spacingBaselineToBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "spacingBaselineToBaseline", main_actor)
    )]
    pub fn spacing_baseline_to_baseline(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.FormatOptions.spacingMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "spacingMask", main_actor)
    )]
    pub fn spacing_mask(main: MainThread) -> NsLayoutConstraintFormatOptions {
        main.never()
    }
}

/// `UIKit.NSLayoutConstraint.Relation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSLayoutConstraint.Relation")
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
