// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiCellAccessoryInsertOptions {
    /// `UIKit.UICellAccessory.InsertOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.InsertOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.InsertOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.InsertOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.InsertOptions.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.InsertOptions.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.LabelOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.LabelOptions")
)]
pub struct UiCellAccessoryLabelOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryLabelOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
