// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutXAxisAnchor {
    /// `UIKit.NSLayoutXAxisAnchor.anchorWithOffset(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "anchorWithOffset(to:)"))]
    pub fn anchor_with_offset(&self, other_anchor: &NsLayoutXAxisAnchor) -> NsLayoutDimension {
        let _ = other_anchor;
        match self.absent {}
    }

    /// `UIKit.NSLayoutXAxisAnchor.constraint(equalToSystemSpacingAfter:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(equalToSystemSpacingAfter:multiplier:)")
    )]
    pub fn constraint_equal_to_system_spacing_after_multiplier(
        &self,
        anchor: &NsLayoutXAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `UIKit.NSLayoutXAxisAnchor.constraint(greaterThanOrEqualToSystemSpacingAfter:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "constraint(greaterThanOrEqualToSystemSpacingAfter:multiplier:)"
        )
    )]
    pub fn constraint_greater_than_or_equal_to_system_spacing_after_multiplier(
        &self,
        anchor: &NsLayoutXAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `UIKit.NSLayoutXAxisAnchor.constraint(lessThanOrEqualToSystemSpacingAfter:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "constraint(lessThanOrEqualToSystemSpacingAfter:multiplier:)"
        )
    )]
    pub fn constraint_less_than_or_equal_to_system_spacing_after_multiplier(
        &self,
        anchor: &NsLayoutXAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `UIKit.NSLayoutXAxisAnchor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsLayoutXAxisAnchor {
        main.never()
    }
}

/// `UIKit.NSLayoutYAxisAnchor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSLayoutYAxisAnchor", main_actor)
)]
pub struct NsLayoutYAxisAnchor {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsLayoutYAxisAnchor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsLayoutYAxisAnchor {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutYAxisAnchor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLayoutYAxisAnchor {
    /// `UIKit.NSLayoutYAxisAnchor.anchorWithOffset(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "anchorWithOffset(to:)"))]
    pub fn anchor_with_offset(&self, other_anchor: &NsLayoutYAxisAnchor) -> NsLayoutDimension {
        let _ = other_anchor;
        match self.absent {}
    }

    /// `UIKit.NSLayoutYAxisAnchor.constraint(equalToSystemSpacingBelow:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(equalToSystemSpacingBelow:multiplier:)")
    )]
    pub fn constraint_equal_to_system_spacing_below_multiplier(
        &self,
        anchor: &NsLayoutYAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `UIKit.NSLayoutYAxisAnchor.constraint(greaterThanOrEqualToSystemSpacingBelow:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "constraint(greaterThanOrEqualToSystemSpacingBelow:multiplier:)"
        )
    )]
    pub fn constraint_greater_than_or_equal_to_system_spacing_below_multiplier(
        &self,
        anchor: &NsLayoutYAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `UIKit.NSLayoutYAxisAnchor.constraint(lessThanOrEqualToSystemSpacingBelow:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "constraint(lessThanOrEqualToSystemSpacingBelow:multiplier:)"
        )
    )]
    pub fn constraint_less_than_or_equal_to_system_spacing_below_multiplier(
        &self,
        anchor: &NsLayoutYAxisAnchor,
        multiplier: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, multiplier);
        match self.absent {}
    }

    /// `UIKit.NSLayoutYAxisAnchor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsLayoutYAxisAnchor {
        main.never()
    }
}

/// `UIKit.NSLineBreakMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.NSLineBreakMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLineBreakMode(pub isize);

impl NsLineBreakMode {
    /// `UIKit.NSLineBreakMode.byWordWrapping`.
    pub const BY_WORD_WRAPPING: NsLineBreakMode = NsLineBreakMode(0);

    /// `UIKit.NSLineBreakMode.byCharWrapping`.
    pub const BY_CHAR_WRAPPING: NsLineBreakMode = NsLineBreakMode(1);

    /// `UIKit.NSLineBreakMode.byClipping`.
    pub const BY_CLIPPING: NsLineBreakMode = NsLineBreakMode(2);

    /// `UIKit.NSLineBreakMode.byTruncatingHead`.
    pub const BY_TRUNCATING_HEAD: NsLineBreakMode = NsLineBreakMode(3);

    /// `UIKit.NSLineBreakMode.byTruncatingTail`.
    pub const BY_TRUNCATING_TAIL: NsLineBreakMode = NsLineBreakMode(4);

    /// `UIKit.NSLineBreakMode.byTruncatingMiddle`.
    pub const BY_TRUNCATING_MIDDLE: NsLineBreakMode = NsLineBreakMode(5);
}

/// `UIKit.NSMutableParagraphStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSMutableParagraphStyle")
)]
pub struct NsMutableParagraphStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableParagraphStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// The value as a `UIKit.NSParagraphStyle`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_paragraph_style(&self) -> NsParagraphStyle {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSMutableParagraphStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableParagraphStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableParagraphStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}
