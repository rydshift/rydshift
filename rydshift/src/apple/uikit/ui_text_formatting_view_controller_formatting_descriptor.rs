// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTextFormattingViewControllerFormattingDescriptor {
    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.fonts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fonts", main_actor, available = "iOS 18.0")
    )]
    pub fn fonts(&self, main: MainThread) -> Vec<UiFont> {
        main.never()
    }

    /// Sets `UIKit.UITextFormattingViewController.FormattingDescriptor.fonts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fonts", set, main_actor, available = "iOS 18.0")
    )]
    pub fn set_fonts(&mut self, main: MainThread, value: &[&UiFont]) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.textColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textColors", main_actor, available = "iOS 18.0")
    )]
    pub fn text_colors(&self, main: MainThread) -> Vec<UiColor> {
        main.never()
    }

    /// Sets `UIKit.UITextFormattingViewController.FormattingDescriptor.textColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textColors", set, main_actor, available = "iOS 18.0")
    )]
    pub fn set_text_colors(&mut self, main: MainThread, value: &[&UiColor]) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.lineHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lineHeight", main_actor, available = "iOS 18.0")
    )]
    pub fn line_height(&self, main: MainThread) -> Option<f64> {
        main.never()
    }

    /// Sets `UIKit.UITextFormattingViewController.FormattingDescriptor.lineHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lineHeight", set, main_actor, available = "iOS 18.0")
    )]
    pub fn set_line_height(&mut self, main: MainThread, value: Option<f64>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.underlinePresent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "underlinePresent", main_actor, available = "iOS 18.0")
    )]
    pub fn underline_present(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `UIKit.UITextFormattingViewController.FormattingDescriptor.underlinePresent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "underlinePresent",
            set,
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn set_underline_present(&mut self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.strikethroughPresent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "strikethroughPresent",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn strikethrough_present(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `UIKit.UITextFormattingViewController.FormattingDescriptor.strikethroughPresent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "strikethroughPresent",
            set,
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn set_strikethrough_present(&mut self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }
}

impl UiTextFormattingViewControllerFormattingDescriptor {
    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.formattingStyleKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "formattingStyleKey", main_actor, available = "iOS 18.0")
    )]
    pub fn formatting_style_key(&self, main: MainThread) -> Option<String> {
        main.never()
    }

    /// Sets `UIKit.UITextFormattingViewController.FormattingDescriptor.formattingStyleKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "formattingStyleKey",
            set,
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn set_formatting_style_key(&mut self, main: MainThread, value: Option<&str>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", main_actor, available = "iOS 18.0")
    )]
    pub fn new(main: MainThread) -> UiTextFormattingViewControllerFormattingDescriptor {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.init(string:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(string:range:)", main_actor, available = "iOS 18.0")
    )]
    pub fn with_string_range(
        main: MainThread,
        string: &NsAttributedString,
        range: NsRange,
    ) -> UiTextFormattingViewControllerFormattingDescriptor {
        let _ = (string, range);
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingDescriptor.init(attributes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(attributes:)", main_actor, available = "iOS 18.0")
    )]
    pub fn with_attributes(
        main: MainThread,
        attributes: &AttributeContainer,
    ) -> UiTextFormattingViewControllerFormattingDescriptor {
        let _ = attributes;
        main.never()
    }
}

/// `UIKit.UITextFormattingViewController.FormattingStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UITextFormattingViewController.FormattingStyle",
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerFormattingStyle {
    pub(crate) absent: Absent,
}

impl Clone for UiTextFormattingViewControllerFormattingStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
