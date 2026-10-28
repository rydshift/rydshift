// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCellAccessoryMultiselectOptions {
    /// `UIKit.UICellAccessory.MultiselectOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.MultiselectOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.MultiselectOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.MultiselectOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.MultiselectOptions.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.MultiselectOptions.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.OutlineDisclosureOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.OutlineDisclosureOptions")
)]
pub struct UiCellAccessoryOutlineDisclosureOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryOutlineDisclosureOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessoryOutlineDisclosureOptions {
    /// `UIKit.UICellAccessory.OutlineDisclosureOptions.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiCellAccessoryOutlineDisclosureOptionsStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.OutlineDisclosureOptions.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: UiCellAccessoryOutlineDisclosureOptionsStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.OutlineDisclosureOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.OutlineDisclosureOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.OutlineDisclosureOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.OutlineDisclosureOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.OutlineDisclosureOptions.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICellAccessory.OutlineDisclosureOptions.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCellAccessoryOutlineDisclosureOptionsStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "header"))]
    Header,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cell"))]
    Cell,
}

/// `UIKit.UICellAccessory.PopUpMenuOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.PopUpMenuOptions")
)]
pub struct UiCellAccessoryPopUpMenuOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryPopUpMenuOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
