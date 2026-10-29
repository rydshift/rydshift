// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiMenuIdentifier {
    /// `UIKit.UIMenu.Identifier.substitutionsPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "substitutionsPanel", main_actor)
    )]
    pub fn substitutions_panel(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.substitutionOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "substitutionOptions", main_actor)
    )]
    pub fn substitution_options(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.transformations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transformations", main_actor)
    )]
    pub fn transformations(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.speech`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "speech", main_actor))]
    pub fn speech(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.lookup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lookup", main_actor))]
    pub fn lookup(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.learn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "learn", main_actor))]
    pub fn learn(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.format`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "format", main_actor))]
    pub fn format(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.autoFill`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoFill", main_actor)
    )]
    pub fn auto_fill(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "font", main_actor))]
    pub fn font(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.textSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textSize", main_actor)
    )]
    pub fn text_size(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }
}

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
