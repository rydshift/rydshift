// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButton {
    /// `UIKit.UIButton.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role"))]
    pub fn role(&self) -> UiButtonRole {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role", set))]
    pub fn set_role(&self, value: UiButtonRole) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.isPointerInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isPointerInteractionEnabled")
    )]
    pub fn is_pointer_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.isPointerInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isPointerInteractionEnabled", set)
    )]
    pub fn set_is_pointer_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<UiMenu> {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&UiMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.preferredMenuElementOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMenuElementOrder"))]
    pub fn preferred_menu_element_order(&self) -> UiContextMenuConfigurationElementOrder {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.preferredMenuElementOrder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredMenuElementOrder", set)
    )]
    pub fn set_preferred_menu_element_order(&self, value: UiContextMenuConfigurationElementOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIButton.changesSelectionAsPrimaryAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "changesSelectionAsPrimaryAction")
    )]
    pub fn changes_selection_as_primary_action(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIButton.changesSelectionAsPrimaryAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "changesSelectionAsPrimaryAction", set)
    )]
    pub fn set_changes_selection_as_primary_action(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiButton {
    /// `UIKit.UIButton.setTitle(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitle(_:for:)"))]
    pub fn set_title(&self, title: Option<&str>, state: &UiControlState) {
        let _ = (title, state);
        match self.absent {}
    }

    /// `UIKit.UIButton.setTitleColor(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitleColor(_:for:)"))]
    pub fn set_title_color(&self, color: Option<&UiColor>, state: &UiControlState) {
        let _ = (color, state);
        match self.absent {}
    }

    /// `UIKit.UIButton.setTitleShadowColor(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitleShadowColor(_:for:)"))]
    pub fn set_title_shadow_color(&self, color: Option<&UiColor>, state: &UiControlState) {
        let _ = (color, state);
        match self.absent {}
    }

    /// `UIKit.UIButton.setImage(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setImage(_:for:)"))]
    pub fn set_image(&self, image: Option<&UiImage>, state: &UiControlState) {
        let _ = (image, state);
        match self.absent {}
    }

    /// `UIKit.UIButton.setBackgroundImage(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setBackgroundImage(_:for:)"))]
    pub fn set_background_image(&self, image: Option<&UiImage>, state: &UiControlState) {
        let _ = (image, state);
        match self.absent {}
    }

    /// `UIKit.UIButton.setPreferredSymbolConfiguration(_:forImageIn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setPreferredSymbolConfiguration(_:forImageIn:)")
    )]
    pub fn set_preferred_symbol_configuration(
        &self,
        configuration: Option<&UiImageSymbolConfiguration>,
        state: &UiControlState,
    ) {
        let _ = (configuration, state);
        match self.absent {}
    }

    /// `UIKit.UIButton.setAttributedTitle(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAttributedTitle(_:for:)"))]
    pub fn set_attributed_title(&self, title: Option<&NsAttributedString>, state: &UiControlState) {
        let _ = (title, state);
        match self.absent {}
    }

    /// `UIKit.UIButton.title(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "title(for:)"))]
    pub fn title(&self, state: &UiControlState) -> Option<String> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIButton.titleColor(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "titleColor(for:)"))]
    pub fn title_color(&self, state: &UiControlState) -> Option<UiColor> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIButton.titleShadowColor(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "titleShadowColor(for:)"))]
    pub fn title_shadow_color(&self, state: &UiControlState) -> Option<UiColor> {
        let _ = state;
        match self.absent {}
    }
}
