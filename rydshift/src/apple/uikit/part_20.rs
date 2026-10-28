// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManagerGlyphProperty {
    /// `UIKit.NSLayoutManager.GlyphProperty.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsLayoutManagerGlyphProperty {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSLayoutManager.GlyphProperty.null`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "null"))]
    pub fn null(platform: Platform) -> NsLayoutManagerGlyphProperty {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.GlyphProperty.controlCharacter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "controlCharacter"))]
    pub fn control_character(platform: Platform) -> NsLayoutManagerGlyphProperty {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.GlyphProperty.elastic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "elastic"))]
    pub fn elastic(platform: Platform) -> NsLayoutManagerGlyphProperty {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.GlyphProperty.nonBaseCharacter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nonBaseCharacter"))]
    pub fn non_base_character(platform: Platform) -> NsLayoutManagerGlyphProperty {
        platform.never()
    }
}

/// `UIKit.NSLayoutManager.TextLayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSLayoutManager.TextLayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLayoutManagerTextLayoutOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}

/// `UIKit.NSLayoutXAxisAnchor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSLayoutXAxisAnchor", main_actor)
)]
pub struct NsLayoutXAxisAnchor {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsLayoutXAxisAnchor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsLayoutXAxisAnchor {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutXAxisAnchor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
