// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSLayoutManagerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSLayoutManagerDelegate")
)]
pub struct AnyNsLayoutManagerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsLayoutManagerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsLayoutManagerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsLayoutManagerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsLayoutManagerDelegate {
    /// An object that conforms to `AppKit.NSLayoutManagerDelegate` by `value`'s impl of `NsLayoutManagerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsLayoutManagerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsLayoutManagerDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSLayoutManagerDelegate`, which a type conforms to through an adapter: `AnyNsLayoutManagerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSLayoutManagerDelegate")
)]
pub trait NsLayoutManagerDelegate: Sized + 'static {}

/// `AppKit.NSLayoutManager.GlyphProperty`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSLayoutManager.GlyphProperty", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutManagerGlyphProperty(pub isize);

impl std::ops::BitOr for NsLayoutManagerGlyphProperty {
    type Output = NsLayoutManagerGlyphProperty;

    fn bitor(self, other: NsLayoutManagerGlyphProperty) -> NsLayoutManagerGlyphProperty {
        NsLayoutManagerGlyphProperty(self.0 | other.0)
    }
}

impl NsLayoutManagerGlyphProperty {
    /// `AppKit.NSLayoutManager.GlyphProperty.null`.
    pub const NULL: NsLayoutManagerGlyphProperty = NsLayoutManagerGlyphProperty(1);

    /// `AppKit.NSLayoutManager.GlyphProperty.controlCharacter`.
    pub const CONTROL_CHARACTER: NsLayoutManagerGlyphProperty = NsLayoutManagerGlyphProperty(2);

    /// `AppKit.NSLayoutManager.GlyphProperty.elastic`.
    pub const ELASTIC: NsLayoutManagerGlyphProperty = NsLayoutManagerGlyphProperty(4);

    /// `AppKit.NSLayoutManager.GlyphProperty.nonBaseCharacter`.
    pub const NON_BASE_CHARACTER: NsLayoutManagerGlyphProperty = NsLayoutManagerGlyphProperty(8);
}

/// `AppKit.NSLayoutManager.TextLayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSLayoutManager.TextLayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutManagerTextLayoutOrientation(pub isize);

impl NsLayoutManagerTextLayoutOrientation {
    /// `AppKit.NSLayoutManager.TextLayoutOrientation.horizontal`.
    pub const HORIZONTAL: NsLayoutManagerTextLayoutOrientation =
        NsLayoutManagerTextLayoutOrientation(0);

    /// `AppKit.NSLayoutManager.TextLayoutOrientation.vertical`.
    pub const VERTICAL: NsLayoutManagerTextLayoutOrientation =
        NsLayoutManagerTextLayoutOrientation(1);
}

/// `AppKit.NSLayoutManager.TypesetterBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSLayoutManager.TypesetterBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutManagerTypesetterBehavior(pub isize);

impl NsLayoutManagerTypesetterBehavior {
    /// `AppKit.NSLayoutManager.TypesetterBehavior.latestBehavior`.
    pub const LATEST_BEHAVIOR: NsLayoutManagerTypesetterBehavior =
        NsLayoutManagerTypesetterBehavior(-1);

    /// `AppKit.NSLayoutManager.TypesetterBehavior.originalBehavior`.
    pub const ORIGINAL_BEHAVIOR: NsLayoutManagerTypesetterBehavior =
        NsLayoutManagerTypesetterBehavior(0);

    /// `AppKit.NSLayoutManager.TypesetterBehavior.behavior_10_2_WithCompatibility`.
    pub const BEHAVIOR_10_2_WITH_COMPATIBILITY: NsLayoutManagerTypesetterBehavior =
        NsLayoutManagerTypesetterBehavior(1);

    /// `AppKit.NSLayoutManager.TypesetterBehavior.behavior_10_2`.
    pub const BEHAVIOR_10_2: NsLayoutManagerTypesetterBehavior =
        NsLayoutManagerTypesetterBehavior(2);

    /// `AppKit.NSLayoutManager.TypesetterBehavior.behavior_10_3`.
    pub const BEHAVIOR_10_3: NsLayoutManagerTypesetterBehavior =
        NsLayoutManagerTypesetterBehavior(3);

    /// `AppKit.NSLayoutManager.TypesetterBehavior.behavior_10_4`.
    pub const BEHAVIOR_10_4: NsLayoutManagerTypesetterBehavior =
        NsLayoutManagerTypesetterBehavior(4);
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

    /// `AppKit.NSLayoutXAxisAnchor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsLayoutXAxisAnchor> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSLayoutXAxisAnchor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLayoutXAxisAnchor {
        platform.never()
    }
}
