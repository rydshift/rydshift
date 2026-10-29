// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiMenuIdentifier {
    /// `UIKit.UIMenu.Identifier.services`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "services", main_actor)
    )]
    pub fn services(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.hide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hide", main_actor))]
    pub fn hide(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.quit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quit", main_actor))]
    pub fn quit(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.newItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "newItem",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn new_item(main: MainThread, since: SinceIos26_0Catalyst26_0) -> UiMenuIdentifier {
        let _ = since;
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.open`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "open", main_actor))]
    pub fn open(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.openRecent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "openRecent", main_actor)
    )]
    pub fn open_recent(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.close`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "close", main_actor))]
    pub fn close(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.print`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "print", main_actor))]
    pub fn print(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.document`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "document", main_actor)
    )]
    pub fn document(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.undoRedo`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "undoRedo", main_actor)
    )]
    pub fn undo_redo(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }
}

impl UiMenuIdentifier {
    /// `UIKit.UIMenu.Identifier.standardEdit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standardEdit", main_actor)
    )]
    pub fn standard_edit(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.find`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "find", main_actor))]
    pub fn find(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.findPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "findPanel",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn find_panel(main: MainThread, since: SinceIos26_0Catalyst26_0) -> UiMenuIdentifier {
        let _ = since;
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.replace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "replace", main_actor)
    )]
    pub fn replace(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.share`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "share", main_actor))]
    pub fn share(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.textStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textStyle", main_actor)
    )]
    pub fn text_style(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.spelling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "spelling", main_actor)
    )]
    pub fn spelling(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.spellingPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "spellingPanel", main_actor)
    )]
    pub fn spelling_panel(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.spellingOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "spellingOptions", main_actor)
    )]
    pub fn spelling_options(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.substitutions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "substitutions", main_actor)
    )]
    pub fn substitutions(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }
}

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
