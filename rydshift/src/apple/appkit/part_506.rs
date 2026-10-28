// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityCustomActions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCustomActions(_:)")
    )]
    pub fn set_accessibility_custom_actions(
        &self,
        accessibility_custom_actions: Option<&[&NsAccessibilityCustomAction]>,
    ) {
        let _ = accessibility_custom_actions;
        match self.absent {}
    }

    /// `AppKit.NSWindow.animator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animator()"))]
    pub fn animator(&self) -> NsWindow {
        match self.absent {}
    }

    /// `AppKit.NSWindow.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> Option<NsAppearance> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance", set))]
    pub fn set_appearance(&self, value: Option<&NsAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.effectiveAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveAppearance"))]
    pub fn effective_appearance(&self) -> NsAppearance {
        match self.absent {}
    }

    /// `AppKit.NSWindow.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }

    /// `AppKit.NSWindow.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }
}

/// `AppKit.NSWindow.AnimationBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSWindow.AnimationBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowAnimationBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "documentWindow"))]
    DocumentWindow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "utilityWindow"))]
    UtilityWindow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alertPanel"))]
    AlertPanel,
}

/// `AppKit.NSWindow.BackingStoreType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSWindow.BackingStoreType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowBackingStoreType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "buffered"))]
    Buffered,
}

/// `AppKit.NSWindow.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSWindow.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowButtonType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "closeButton"))]
    CloseButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "miniaturizeButton"))]
    MiniaturizeButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zoomButton"))]
    ZoomButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "toolbarButton"))]
    ToolbarButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "documentIconButton"))]
    DocumentIconButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "documentVersionsButton"))]
    DocumentVersionsButton,
}

/// `AppKit.NSWindow.CollectionBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWindow.CollectionBehavior")
)]
pub struct NsWindowCollectionBehavior {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowCollectionBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowCollectionBehavior {
    /// `AppKit.NSWindow.CollectionBehavior.canJoinAllSpaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "canJoinAllSpaces", main_actor)
    )]
    pub fn can_join_all_spaces(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.moveToActiveSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "moveToActiveSpace", main_actor)
    )]
    pub fn move_to_active_space(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.managed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "managed", main_actor)
    )]
    pub fn managed(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.transient`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transient", main_actor)
    )]
    pub fn transient(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.stationary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stationary", main_actor)
    )]
    pub fn stationary(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.participatesInCycle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "participatesInCycle", main_actor)
    )]
    pub fn participates_in_cycle(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.ignoresCycle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ignoresCycle", main_actor)
    )]
    pub fn ignores_cycle(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenPrimary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenPrimary", main_actor)
    )]
    pub fn full_screen_primary(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenAuxiliary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenAuxiliary", main_actor)
    )]
    pub fn full_screen_auxiliary(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenNone`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenNone", main_actor)
    )]
    pub fn full_screen_none(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }
}
