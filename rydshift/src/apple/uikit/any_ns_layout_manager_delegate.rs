// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.NSLayoutManagerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSLayoutManagerDelegate")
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
    /// An object that conforms to `UIKit.NSLayoutManagerDelegate` by `value`'s impl of `NsLayoutManagerDelegate`, holding `value` until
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

/// `UIKit.NSLayoutManagerDelegate`, which a type conforms to through an adapter: `AnyNsLayoutManagerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.NSLayoutManagerDelegate")
)]
pub trait NsLayoutManagerDelegate: Sized + 'static {}

/// `UIKit.NSLayoutManager.GlyphProperty`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSLayoutManager.GlyphProperty", options)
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
    /// `UIKit.NSLayoutManager.GlyphProperty.null`.
    pub const NULL: NsLayoutManagerGlyphProperty = NsLayoutManagerGlyphProperty(1);

    /// `UIKit.NSLayoutManager.GlyphProperty.controlCharacter`.
    pub const CONTROL_CHARACTER: NsLayoutManagerGlyphProperty = NsLayoutManagerGlyphProperty(2);

    /// `UIKit.NSLayoutManager.GlyphProperty.elastic`.
    pub const ELASTIC: NsLayoutManagerGlyphProperty = NsLayoutManagerGlyphProperty(4);

    /// `UIKit.NSLayoutManager.GlyphProperty.nonBaseCharacter`.
    pub const NON_BASE_CHARACTER: NsLayoutManagerGlyphProperty = NsLayoutManagerGlyphProperty(8);
}

/// `UIKit.NSLayoutManager.TextLayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSLayoutManager.TextLayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutManagerTextLayoutOrientation(pub isize);

impl NsLayoutManagerTextLayoutOrientation {
    /// `UIKit.NSLayoutManager.TextLayoutOrientation.horizontal`.
    pub const HORIZONTAL: NsLayoutManagerTextLayoutOrientation =
        NsLayoutManagerTextLayoutOrientation(0);

    /// `UIKit.NSLayoutManager.TextLayoutOrientation.vertical`.
    pub const VERTICAL: NsLayoutManagerTextLayoutOrientation =
        NsLayoutManagerTextLayoutOrientation(1);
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

    /// `UIKit.NSLayoutXAxisAnchor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsLayoutXAxisAnchor> {
        let _ = coder;
        main.never()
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
