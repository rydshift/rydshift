// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBarButtonItem {
    /// `UIKit.UIBarButtonItem.customView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customView"))]
    pub fn custom_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.customView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customView", set))]
    pub fn set_custom_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryAction"))]
    pub fn primary_action(&self) -> Option<UiAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryAction", set))]
    pub fn set_primary_action(&self, value: Option<&UiAction>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<UiMenu> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&UiMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.preferredMenuElementOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMenuElementOrder"))]
    pub fn preferred_menu_element_order(&self) -> UiContextMenuConfigurationElementOrder {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.preferredMenuElementOrder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredMenuElementOrder", set)
    )]
    pub fn set_preferred_menu_element_order(&self, value: UiContextMenuConfigurationElementOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.changesSelectionAsPrimaryAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "changesSelectionAsPrimaryAction")
    )]
    pub fn changes_selection_as_primary_action(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.changesSelectionAsPrimaryAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "changesSelectionAsPrimaryAction", set)
    )]
    pub fn set_changes_selection_as_primary_action(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiBarButtonItem {
    /// `UIKit.UIBarButtonItem.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.isSymbolAnimationEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSymbolAnimationEnabled"))]
    pub fn is_symbol_animation_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.isSymbolAnimationEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSymbolAnimationEnabled", set)
    )]
    pub fn set_is_symbol_animation_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.menuRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuRepresentation"))]
    pub fn menu_representation(&self) -> Option<UiMenuElement> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.menuRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuRepresentation", set))]
    pub fn set_menu_representation(&self, value: Option<&UiMenuElement>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.hidesSharedBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "hidesSharedBackground",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn hides_shared_background(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.hidesSharedBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "hidesSharedBackground",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_hides_shared_background(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }
}
