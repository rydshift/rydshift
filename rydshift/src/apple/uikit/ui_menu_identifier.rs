// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIMenu.Identifier`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIMenu.Identifier"))]
pub struct UiMenuIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiMenuIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiMenuIdentifier {
    /// `UIKit.UIMenu.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> UiMenuIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiMenuIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.application`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "application", main_actor)
    )]
    pub fn application(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.file`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "file", main_actor))]
    pub fn file(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.edit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "edit", main_actor))]
    pub fn edit(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "view", main_actor))]
    pub fn view(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "window", main_actor))]
    pub fn window(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.help`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "help", main_actor))]
    pub fn help(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.about`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "about", main_actor))]
    pub fn about(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }

    /// `UIKit.UIMenu.Identifier.preferences`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferences", main_actor)
    )]
    pub fn preferences(main: MainThread) -> UiMenuIdentifier {
        main.never()
    }
}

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
