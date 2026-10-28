// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSLayoutManager.GlyphProperty`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSLayoutManager.GlyphProperty")
)]
pub struct NsLayoutManagerGlyphProperty {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutManagerGlyphProperty {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutManagerGlyphProperty {
    /// `AppKit.NSLayoutManager.GlyphProperty.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsLayoutManagerGlyphProperty {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSLayoutManager.GlyphProperty.null`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "null"))]
    pub fn null(platform: Platform) -> NsLayoutManagerGlyphProperty {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.GlyphProperty.controlCharacter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "controlCharacter"))]
    pub fn control_character(platform: Platform) -> NsLayoutManagerGlyphProperty {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.GlyphProperty.elastic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "elastic"))]
    pub fn elastic(platform: Platform) -> NsLayoutManagerGlyphProperty {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.GlyphProperty.nonBaseCharacter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nonBaseCharacter"))]
    pub fn non_base_character(platform: Platform) -> NsLayoutManagerGlyphProperty {
        platform.never()
    }
}

/// `AppKit.NSLayoutManager.TextLayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSLayoutManager.TextLayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLayoutManagerTextLayoutOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}

/// `AppKit.NSLayoutManager.TypesetterBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSLayoutManager.TypesetterBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLayoutManagerTypesetterBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "latestBehavior"))]
    LatestBehavior,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "originalBehavior"))]
    OriginalBehavior,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "behavior_10_2_WithCompatibility")
    )]
    Behavior102WithCompatibility,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "behavior_10_2"))]
    Behavior102,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "behavior_10_3"))]
    Behavior103,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "behavior_10_4"))]
    Behavior104,
}

/// `AppKit.NSLayoutXAxisAnchor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutXAxisAnchor"))]
pub struct NsLayoutXAxisAnchor {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutXAxisAnchor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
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
    /// `AppKit.NSLayoutXAxisAnchor.anchorWithOffset(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "anchorWithOffset(to:)"))]
    pub fn anchor_with_offset(&self, other_anchor: &NsLayoutXAxisAnchor) -> NsLayoutDimension {
        let _ = other_anchor;
        match self.absent {}
    }

    /// `AppKit.NSLayoutXAxisAnchor.constraint(equalToSystemSpacingAfter:multiplier:)`.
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

    /// `AppKit.NSLayoutXAxisAnchor.constraint(greaterThanOrEqualToSystemSpacingAfter:multiplier:)`.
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

    /// `AppKit.NSLayoutXAxisAnchor.constraint(lessThanOrEqualToSystemSpacingAfter:multiplier:)`.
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

    /// `AppKit.NSLayoutXAxisAnchor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLayoutXAxisAnchor {
        platform.never()
    }
}

/// `AppKit.NSLayoutYAxisAnchor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutYAxisAnchor"))]
pub struct NsLayoutYAxisAnchor {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutYAxisAnchor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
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
