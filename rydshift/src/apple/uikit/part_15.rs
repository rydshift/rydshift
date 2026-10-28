// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutConstraintAttribute {
    /// `UIKit.NSLayoutConstraint.Attribute.left`.
    pub const LEFT: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(1);

    /// `UIKit.NSLayoutConstraint.Attribute.right`.
    pub const RIGHT: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(2);

    /// `UIKit.NSLayoutConstraint.Attribute.top`.
    pub const TOP: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(3);

    /// `UIKit.NSLayoutConstraint.Attribute.bottom`.
    pub const BOTTOM: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(4);

    /// `UIKit.NSLayoutConstraint.Attribute.leading`.
    pub const LEADING: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(5);

    /// `UIKit.NSLayoutConstraint.Attribute.trailing`.
    pub const TRAILING: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(6);

    /// `UIKit.NSLayoutConstraint.Attribute.width`.
    pub const WIDTH: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(7);

    /// `UIKit.NSLayoutConstraint.Attribute.height`.
    pub const HEIGHT: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(8);

    /// `UIKit.NSLayoutConstraint.Attribute.centerX`.
    pub const CENTER_X: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(9);

    /// `UIKit.NSLayoutConstraint.Attribute.centerY`.
    pub const CENTER_Y: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(10);

    /// `UIKit.NSLayoutConstraint.Attribute.lastBaseline`.
    pub const LAST_BASELINE: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(11);

    /// `UIKit.NSLayoutConstraint.Attribute.firstBaseline`.
    pub const FIRST_BASELINE: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(12);

    /// `UIKit.NSLayoutConstraint.Attribute.leftMargin`.
    pub const LEFT_MARGIN: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(13);

    /// `UIKit.NSLayoutConstraint.Attribute.rightMargin`.
    pub const RIGHT_MARGIN: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(14);

    /// `UIKit.NSLayoutConstraint.Attribute.topMargin`.
    pub const TOP_MARGIN: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(15);

    /// `UIKit.NSLayoutConstraint.Attribute.bottomMargin`.
    pub const BOTTOM_MARGIN: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(16);

    /// `UIKit.NSLayoutConstraint.Attribute.leadingMargin`.
    pub const LEADING_MARGIN: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(17);

    /// `UIKit.NSLayoutConstraint.Attribute.trailingMargin`.
    pub const TRAILING_MARGIN: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(18);

    /// `UIKit.NSLayoutConstraint.Attribute.centerXWithinMargins`.
    pub const CENTER_X_WITHIN_MARGINS: NsLayoutConstraintAttribute =
        NsLayoutConstraintAttribute(19);

    /// `UIKit.NSLayoutConstraint.Attribute.centerYWithinMargins`.
    pub const CENTER_Y_WITHIN_MARGINS: NsLayoutConstraintAttribute =
        NsLayoutConstraintAttribute(20);

    /// `UIKit.NSLayoutConstraint.Attribute.notAnAttribute`.
    pub const NOT_AN_ATTRIBUTE: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(0);
}

/// `UIKit.NSLayoutConstraint.Axis`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.NSLayoutConstraint.Axis"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutConstraintAxis(pub isize);

impl NsLayoutConstraintAxis {
    /// `UIKit.NSLayoutConstraint.Axis.horizontal`.
    pub const HORIZONTAL: NsLayoutConstraintAxis = NsLayoutConstraintAxis(0);

    /// `UIKit.NSLayoutConstraint.Axis.vertical`.
    pub const VERTICAL: NsLayoutConstraintAxis = NsLayoutConstraintAxis(1);
}

/// `UIKit.NSLayoutConstraint.FormatOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSLayoutConstraint.FormatOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutConstraintFormatOptions(pub usize);

impl std::ops::BitOr for NsLayoutConstraintFormatOptions {
    type Output = NsLayoutConstraintFormatOptions;

    fn bitor(self, other: NsLayoutConstraintFormatOptions) -> NsLayoutConstraintFormatOptions {
        NsLayoutConstraintFormatOptions(self.0 | other.0)
    }
}

impl NsLayoutConstraintFormatOptions {
    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllLeft`.
    pub const ALIGN_ALL_LEFT: NsLayoutConstraintFormatOptions = NsLayoutConstraintFormatOptions(2);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllRight`.
    pub const ALIGN_ALL_RIGHT: NsLayoutConstraintFormatOptions = NsLayoutConstraintFormatOptions(4);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllTop`.
    pub const ALIGN_ALL_TOP: NsLayoutConstraintFormatOptions = NsLayoutConstraintFormatOptions(8);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllBottom`.
    pub const ALIGN_ALL_BOTTOM: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(16);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllLeading`.
    pub const ALIGN_ALL_LEADING: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(32);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllTrailing`.
    pub const ALIGN_ALL_TRAILING: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(64);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllCenterX`.
    pub const ALIGN_ALL_CENTER_X: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(512);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllCenterY`.
    pub const ALIGN_ALL_CENTER_Y: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(1024);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllLastBaseline`.
    pub const ALIGN_ALL_LAST_BASELINE: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(2048);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignAllFirstBaseline`.
    pub const ALIGN_ALL_FIRST_BASELINE: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(4096);

    /// `UIKit.NSLayoutConstraint.FormatOptions.alignmentMask`.
    pub const ALIGNMENT_MASK: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(65535);

    /// `UIKit.NSLayoutConstraint.FormatOptions.directionLeadingToTrailing`.
    pub const DIRECTION_LEADING_TO_TRAILING: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(0);

    /// `UIKit.NSLayoutConstraint.FormatOptions.directionLeftToRight`.
    pub const DIRECTION_LEFT_TO_RIGHT: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(65536);

    /// `UIKit.NSLayoutConstraint.FormatOptions.directionRightToLeft`.
    pub const DIRECTION_RIGHT_TO_LEFT: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(131072);

    /// `UIKit.NSLayoutConstraint.FormatOptions.directionMask`.
    pub const DIRECTION_MASK: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(196608);

    /// `UIKit.NSLayoutConstraint.FormatOptions.spacingBaselineToBaseline`.
    pub const SPACING_BASELINE_TO_BASELINE: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(524288);

    /// `UIKit.NSLayoutConstraint.FormatOptions.spacingMask`.
    pub const SPACING_MASK: NsLayoutConstraintFormatOptions =
        NsLayoutConstraintFormatOptions(524288);
}

/// `UIKit.NSLayoutConstraint.Relation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSLayoutConstraint.Relation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutConstraintRelation(pub isize);

impl NsLayoutConstraintRelation {
    /// `UIKit.NSLayoutConstraint.Relation.lessThanOrEqual`.
    pub const LESS_THAN_OR_EQUAL: NsLayoutConstraintRelation = NsLayoutConstraintRelation(-1);

    /// `UIKit.NSLayoutConstraint.Relation.equal`.
    pub const EQUAL: NsLayoutConstraintRelation = NsLayoutConstraintRelation(0);

    /// `UIKit.NSLayoutConstraint.Relation.greaterThanOrEqual`.
    pub const GREATER_THAN_OR_EQUAL: NsLayoutConstraintRelation = NsLayoutConstraintRelation(1);
}

/// `UIKit.NSLayoutDimension`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSLayoutDimension", main_actor)
)]
pub struct NsLayoutDimension {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsLayoutDimension {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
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
