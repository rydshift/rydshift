// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICellAccessory`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UICellAccessory"))]
pub struct UiCellAccessory {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessory {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessory {
    /// `UIKit.UICellAccessory.disclosureIndicator(displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "disclosureIndicator(displayed:options:)")
    )]
    pub fn disclosure_indicator(
        platform: Platform,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryDisclosureIndicatorOptions,
    ) -> UiCellAccessory {
        let _ = (displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.checkmark(displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "checkmark(displayed:options:)")
    )]
    pub fn checkmark(
        platform: Platform,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryCheckmarkOptions,
    ) -> UiCellAccessory {
        let _ = (displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.reorder(displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "reorder(displayed:options:)")
    )]
    pub fn reorder(
        platform: Platform,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryReorderOptions,
    ) -> UiCellAccessory {
        let _ = (displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.multiselect(displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "multiselect(displayed:options:)")
    )]
    pub fn multiselect(
        platform: Platform,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryMultiselectOptions,
    ) -> UiCellAccessory {
        let _ = (displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.label(text:displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "label(text:displayed:options:)")
    )]
    pub fn label(
        platform: Platform,
        text: &str,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryLabelOptions,
    ) -> UiCellAccessory {
        let _ = (text, displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.customView(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "customView(configuration:)")
    )]
    pub fn custom_view(
        platform: Platform,
        configuration: &UiCellAccessoryCustomViewConfiguration,
    ) -> UiCellAccessory {
        let _ = configuration;
        platform.never()
    }
}

/// `UIKit.UICellAccessory.CheckmarkOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.CheckmarkOptions")
)]
pub struct UiCellAccessoryCheckmarkOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryCheckmarkOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessoryCheckmarkOptions {
    /// `UIKit.UICellAccessory.CheckmarkOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.CheckmarkOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.CheckmarkOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.CheckmarkOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.CustomViewConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.CustomViewConfiguration")
)]
pub struct UiCellAccessoryCustomViewConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryCustomViewConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
