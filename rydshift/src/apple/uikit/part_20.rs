// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
    /// `UIKit.NSLayoutManager.glyph(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "glyph(at:)"))]
    pub fn glyph(&self, glyph_index: isize) -> u16 {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSLayoutManager.ControlCharacterAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSLayoutManager.ControlCharacterAction", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutManagerControlCharacterAction(pub isize);

impl std::ops::BitOr for NsLayoutManagerControlCharacterAction {
    type Output = NsLayoutManagerControlCharacterAction;

    fn bitor(
        self,
        other: NsLayoutManagerControlCharacterAction,
    ) -> NsLayoutManagerControlCharacterAction {
        NsLayoutManagerControlCharacterAction(self.0 | other.0)
    }
}

impl NsLayoutManagerControlCharacterAction {
    /// `UIKit.NSLayoutManager.ControlCharacterAction.zeroAdvancement`.
    pub const ZERO_ADVANCEMENT: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(1);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.whitespace`.
    pub const WHITESPACE: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(2);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.horizontalTab`.
    pub const HORIZONTAL_TAB: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(4);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.lineBreak`.
    pub const LINE_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(8);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.paragraphBreak`.
    pub const PARAGRAPH_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(16);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.containerBreak`.
    pub const CONTAINER_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(32);
}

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
