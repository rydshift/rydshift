// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCellAccessoryPopUpMenuOptions {
    /// `UIKit.UICellAccessory.PopUpMenuOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.PopUpMenuOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.PopUpMenuOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.PopUpMenuOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.ReorderOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.ReorderOptions")
)]
pub struct UiCellAccessoryReorderOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryReorderOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessoryReorderOptions {
    /// `UIKit.UICellAccessory.ReorderOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.ReorderOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.ReorderOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.ReorderOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.ReorderOptions.showsVerticalSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsVerticalSeparator"))]
    pub fn shows_vertical_separator(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.ReorderOptions.showsVerticalSeparator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsVerticalSeparator", set)
    )]
    pub fn set_shows_vertical_separator(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellConfigurationState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellConfigurationState")
)]
pub struct UiCellConfigurationState {
    pub(crate) absent: Absent,
}

impl Clone for UiCellConfigurationState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellConfigurationState {
    /// `UIKit.UICellConfigurationState.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection", set))]
    pub fn set_trait_collection(&mut self, value: &UiTraitCollection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.isDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisabled"))]
    pub fn is_disabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisabled", set))]
    pub fn set_is_disabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.isFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocused"))]
    pub fn is_focused(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocused", set))]
    pub fn set_is_focused(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
