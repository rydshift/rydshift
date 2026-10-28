// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTouchBarItem {
    /// `AppKit.NSTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTouchBarItem> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTouchBarItem.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> NsTouchBarItemIdentifier {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.visibilityPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibilityPriority"))]
    pub fn visibility_priority(&self) -> NsTouchBarItemPriority {
        match self.absent {}
    }

    /// Sets `AppKit.NSTouchBarItem.visibilityPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibilityPriority", set))]
    pub fn set_visibility_priority(&self, value: &NsTouchBarItemPriority) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController"))]
    pub fn view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTouchBarItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSTouchBarItem.Identifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTouchBarItem.Identifier")
)]
pub struct NsTouchBarItemIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for NsTouchBarItemIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTouchBarItemIdentifier {
    /// `AppKit.NSTouchBarItem.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> NsTouchBarItemIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsTouchBarItemIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.fixedSpaceSmall`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fixedSpaceSmall", main_actor)
    )]
    pub fn fixed_space_small(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.fixedSpaceLarge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fixedSpaceLarge", main_actor)
    )]
    pub fn fixed_space_large(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.flexibleSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "flexibleSpace", main_actor)
    )]
    pub fn flexible_space(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.otherItemsProxy`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "otherItemsProxy", main_actor)
    )]
    pub fn other_items_proxy(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.characterPicker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "characterPicker", main_actor)
    )]
    pub fn character_picker(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.textColorPicker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textColorPicker", main_actor)
    )]
    pub fn text_color_picker(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.textStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textStyle", main_actor)
    )]
    pub fn text_style(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.textAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textAlignment", main_actor)
    )]
    pub fn text_alignment(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }
}

impl NsTouchBarItemIdentifier {
    /// `AppKit.NSTouchBarItem.Identifier.textList`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textList", main_actor)
    )]
    pub fn text_list(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.textFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textFormat", main_actor)
    )]
    pub fn text_format(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Identifier.candidateList`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "candidateList", main_actor)
    )]
    pub fn candidate_list(main: MainThread) -> NsTouchBarItemIdentifier {
        main.never()
    }
}

/// `AppKit.NSTouchBarItem.Priority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTouchBarItem.Priority")
)]
pub struct NsTouchBarItemPriority {
    pub(crate) absent: Absent,
}

impl Clone for NsTouchBarItemPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTouchBarItemPriority {
    /// `AppKit.NSTouchBarItem.Priority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: f32) -> NsTouchBarItemPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Priority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: f32) -> NsTouchBarItemPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Priority.high`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "high", main_actor))]
    pub fn high(main: MainThread) -> NsTouchBarItemPriority {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Priority.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal", main_actor))]
    pub fn normal(main: MainThread) -> NsTouchBarItemPriority {
        main.never()
    }

    /// `AppKit.NSTouchBarItem.Priority.low`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "low", main_actor))]
    pub fn low(main: MainThread) -> NsTouchBarItemPriority {
        main.never()
    }
}
