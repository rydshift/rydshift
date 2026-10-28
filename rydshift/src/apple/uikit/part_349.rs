// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextFormattingViewControllerConfiguration {
    /// `UIKit.UITextFormattingViewController.Configuration.formattingStyles`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "formattingStyles", available = "iOS 18.0")
    )]
    pub fn formatting_styles(&self) -> Option<Vec<UiTextFormattingViewControllerFormattingStyle>> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextFormattingViewController.Configuration.formattingStyles`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "formattingStyles", set, available = "iOS 18.0")
    )]
    pub fn set_formatting_styles(
        &self,
        value: Option<&[&UiTextFormattingViewControllerFormattingStyle]>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.Configuration.groups`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "groups", available = "iOS 18.0")
    )]
    pub fn groups(&self) -> Vec<UiTextFormattingViewControllerComponentGroup> {
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.Configuration.fontPickerConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fontPickerConfiguration", available = "iOS 18.0")
    )]
    pub fn font_picker_configuration(&self) -> Option<UiFontPickerViewControllerConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextFormattingViewController.Configuration.fontPickerConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fontPickerConfiguration", set, available = "iOS 18.0")
    )]
    pub fn set_font_picker_configuration(
        &self,
        value: Option<&UiFontPickerViewControllerConfiguration>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.Configuration.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0")
    )]
    pub fn new(main: MainThread) -> UiTextFormattingViewControllerConfiguration {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Configuration.init(groups:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(groups:)", available = "iOS 18.0")
    )]
    pub fn with_groups(
        main: MainThread,
        groups: &[&UiTextFormattingViewControllerComponentGroup],
    ) -> UiTextFormattingViewControllerConfiguration {
        let _ = groups;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Configuration.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "iOS 18.0")
    )]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiTextFormattingViewControllerConfiguration> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Configuration.encode(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(with:)", available = "iOS 18.0")
    )]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.Configuration.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding", available = "iOS 18.0")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UITextFormattingViewController.FormattingDescriptor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UITextFormattingViewController.FormattingDescriptor",
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerFormattingDescriptor {
    pub(crate) absent: Absent,
}

impl Clone for UiTextFormattingViewControllerFormattingDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
