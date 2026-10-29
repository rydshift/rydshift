// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiMenuIdentifier {
    /// `UIKit.UIMenu.Identifier.textColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textColor", main_actor)
    )]
    pub fn text_color(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.textStylePasteboard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textStylePasteboard", main_actor)
    )]
    pub fn text_style_pasteboard(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "text", main_actor))]
    pub fn text(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.writingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "writingDirection", main_actor)
    )]
    pub fn writing_direction(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.alignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alignment", main_actor)
    )]
    pub fn alignment(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.toolbar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "toolbar", main_actor)
    )]
    pub fn toolbar(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.sidebar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sidebar", main_actor)
    )]
    pub fn sidebar(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.fullscreen`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullscreen", main_actor)
    )]
    pub fn fullscreen(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.minimizeAndZoom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "minimizeAndZoom", main_actor)
    )]
    pub fn minimize_and_zoom(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.bringAllToFront`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "bringAllToFront", main_actor)
    )]
    pub fn bring_all_to_front(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }
}

impl UiMenuIdentifier {
    /// `UIKit.UIMenu.Identifier.root`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "root", main_actor))]
    pub fn root(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }
}

/// `any UIKit.UIMenuLeaf`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIMenuLeaf", main_actor)
)]
pub struct AnyUiMenuLeaf {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiMenuLeaf {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiMenuLeaf {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiMenuLeaf) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIMenu.Options`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIMenu.Options", options))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiMenuOptions(pub usize);

impl std::ops::BitOr for UiMenuOptions {
    type Output = UiMenuOptions;

    fn bitor(self, other: UiMenuOptions) -> UiMenuOptions {
        UiMenuOptions(self.0 | other.0)
    }
}

impl UiMenuOptions {
    /// `UIKit.UIMenu.Options.displayInline`.
    pub const DISPLAY_INLINE: UiMenuOptions = UiMenuOptions(1);

    /// `UIKit.UIMenu.Options.destructive`.
    pub const DESTRUCTIVE: UiMenuOptions = UiMenuOptions(2);

    /// `UIKit.UIMenu.Options.singleSelection`.
    pub const SINGLE_SELECTION: UiMenuOptions = UiMenuOptions(32);

    /// `UIKit.UIMenu.Options.displayAsPalette`.
    pub const DISPLAY_AS_PALETTE: UiMenuOptions = UiMenuOptions(128);
}

/// `UIKit.UIMenuSystem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMenuSystem", main_actor)
)]
pub struct UiMenuSystem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiMenuSystem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiMenuSystem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIMenuSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMenuSystem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMenuSystem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiMenuSystem {
    /// `UIKit.UIMenuSystem.main`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "main"))]
    pub fn main(main: MainThread) -> UiMenuSystem {
        main.never()
    }

    /// `UIKit.UIMenuSystem.context`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "context"))]
    pub fn context(main: MainThread) -> UiMenuSystem {
        main.never()
    }

    /// `UIKit.UIMenuSystem.setNeedsRebuild()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsRebuild()"))]
    pub fn set_needs_rebuild(&self) {
        match self.absent {}
    }

    /// `UIKit.UIMenuSystem.setNeedsRevalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsRevalidate()"))]
    pub fn set_needs_revalidate(&self) {
        match self.absent {}
    }

    /// `UIKit.UIMenuSystem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiMenuSystem {
        main.never()
    }
}

/// `UIKit.UIModalPresentationStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIModalPresentationStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiModalPresentationStyle(pub isize);
