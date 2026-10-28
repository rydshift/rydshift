// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBarButtonItem {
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
}

impl UiBarButtonItem {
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

    /// `UIKit.UIBarButtonItem.sharesBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "sharesBackground",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn shares_background(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.sharesBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "sharesBackground",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_shares_background(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.identifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "identifier", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn identifier(&self, since: SinceIos26_0Catalyst26_0) -> Option<String> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UIBarButtonItem.identifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "identifier",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_identifier(&self, since: SinceIos26_0Catalyst26_0, value: Option<&str>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.creatingFixedGroup()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "creatingFixedGroup()"))]
    pub fn creating_fixed_group(&self) -> UiBarButtonItemGroup {
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.creatingMovableGroup(customizationIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "creatingMovableGroup(customizationIdentifier:)")
    )]
    pub fn creating_movable_group(&self, customization_identifier: &str) -> UiBarButtonItemGroup {
        let _ = customization_identifier;
        match self.absent {}
    }

    /// `UIKit.UIBarButtonItem.setBackgroundImage(_:for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackgroundImage(_:for:barMetrics:)")
    )]
    pub fn set_background_image_for_bar_metrics(
        &self,
        background_image: Option<&UiImage>,
        state: UiControlState,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, state, bar_metrics);
        match self.absent {}
    }
}
