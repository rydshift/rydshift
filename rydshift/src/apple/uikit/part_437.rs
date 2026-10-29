// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextFormattingViewControllerFormattingStyle {
    /// `UIKit.UITextFormattingViewController.FormattingStyle.styleKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "styleKey", main_actor, available = "iOS 18.0")
    )]
    pub fn style_key(&self, main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingStyle.title`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "title", main_actor, available = "iOS 18.0")
    )]
    pub fn title(&self, main: MainThread) -> LocalizedStringResource {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingStyle.attributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributes", main_actor, available = "iOS 18.0")
    )]
    pub fn attributes(&self, main: MainThread) -> AttributeContainer {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.FormattingStyle.init(styleKey:title:attributes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(styleKey:title:attributes:)",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn with_style_key_title_attributes(
        main: MainThread,
        style_key: &str,
        title: &LocalizedStringResource,
        attributes: &AttributeContainer,
    ) -> UiTextFormattingViewControllerFormattingStyle {
        let _ = (style_key, title, attributes);
        main.never()
    }
}

/// `UIKit.UITextFormattingViewController.Highlight`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UITextFormattingViewController.Highlight",
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerHighlight {
    pub(crate) absent: Absent,
}

impl Clone for UiTextFormattingViewControllerHighlight {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTextFormattingViewControllerHighlight {
    /// `UIKit.UITextFormattingViewController.Highlight.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", main_actor, available = "iOS 18.0")
    )]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: &str,
    ) -> UiTextFormattingViewControllerHighlight {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Highlight.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", main_actor, available = "iOS 18.0")
    )]
    pub fn default(main: MainThread) -> UiTextFormattingViewControllerHighlight {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Highlight.purple`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "purple", main_actor, available = "iOS 18.0")
    )]
    pub fn purple(main: MainThread) -> UiTextFormattingViewControllerHighlight {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Highlight.pink`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pink", main_actor, available = "iOS 18.0")
    )]
    pub fn pink(main: MainThread) -> UiTextFormattingViewControllerHighlight {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Highlight.orange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orange", main_actor, available = "iOS 18.0")
    )]
    pub fn orange(main: MainThread) -> UiTextFormattingViewControllerHighlight {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Highlight.mint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mint", main_actor, available = "iOS 18.0")
    )]
    pub fn mint(main: MainThread) -> UiTextFormattingViewControllerHighlight {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Highlight.blue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "blue", main_actor, available = "iOS 18.0")
    )]
    pub fn blue(main: MainThread) -> UiTextFormattingViewControllerHighlight {
        main.never()
    }
}

/// `UIKit.UITextFormattingViewController.TextAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UITextFormattingViewController.TextAlignment",
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerTextAlignment {
    pub(crate) absent: Absent,
}

impl Clone for UiTextFormattingViewControllerTextAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
