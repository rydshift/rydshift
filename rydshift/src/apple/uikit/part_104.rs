// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCellAccessoryCustomViewConfiguration {
    /// `UIKit.UICellAccessory.CustomViewConfiguration.customView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customView"))]
    pub fn custom_view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.CustomViewConfiguration.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.CustomViewConfiguration.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.CustomViewConfiguration.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.CustomViewConfiguration.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.CustomViewConfiguration.maintainsFixedSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maintainsFixedSize"))]
    pub fn maintains_fixed_size(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.CustomViewConfiguration.maintainsFixedSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maintainsFixedSize", set))]
    pub fn set_maintains_fixed_size(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.DeleteOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.DeleteOptions")
)]
pub struct UiCellAccessoryDeleteOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryDeleteOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessoryDeleteOptions {
    /// `UIKit.UICellAccessory.DeleteOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.DeleteOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.DeleteOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.DeleteOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.DeleteOptions.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.DeleteOptions.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.DetailOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.DetailOptions")
)]
pub struct UiCellAccessoryDetailOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryDetailOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessoryDetailOptions {
    /// `UIKit.UICellAccessory.DetailOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.DetailOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.DetailOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.DetailOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.DisclosureIndicatorOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.DisclosureIndicatorOptions")
)]
pub struct UiCellAccessoryDisclosureIndicatorOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryDisclosureIndicatorOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessoryDisclosureIndicatorOptions {
    /// `UIKit.UICellAccessory.DisclosureIndicatorOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.DisclosureIndicatorOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.DisclosureIndicatorOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.DisclosureIndicatorOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.DisplayedState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICellAccessory.DisplayedState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCellAccessoryDisplayedState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "whenEditing"))]
    WhenEditing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "whenNotEditing"))]
    WhenNotEditing,
}

/// `UIKit.UICellAccessory.InsertOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.InsertOptions")
)]
pub struct UiCellAccessoryInsertOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryInsertOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
