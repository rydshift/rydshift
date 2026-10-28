// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextFormattingViewControllerTextAlignment {
    /// `UIKit.UITextFormattingViewController.TextAlignment.init(nsTextAlignment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(nsTextAlignment:)", main_actor, available = "iOS 18.0")
    )]
    pub fn with_ns_text_alignment(
        main: MainThread,
        ns_text_alignment: NsTextAlignment,
    ) -> UiTextFormattingViewControllerTextAlignment {
        let _ = ns_text_alignment;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextAlignment.nsTextAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "nsTextAlignment", main_actor, available = "iOS 18.0")
    )]
    pub fn ns_text_alignment(&self, main: MainThread) -> NsTextAlignment {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextAlignment.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", main_actor, available = "iOS 18.0")
    )]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: &str,
    ) -> UiTextFormattingViewControllerTextAlignment {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextAlignment.left`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "left", main_actor, available = "iOS 18.0")
    )]
    pub fn left(main: MainThread) -> UiTextFormattingViewControllerTextAlignment {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextAlignment.center`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "center", main_actor, available = "iOS 18.0")
    )]
    pub fn center(main: MainThread) -> UiTextFormattingViewControllerTextAlignment {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextAlignment.right`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "right", main_actor, available = "iOS 18.0")
    )]
    pub fn right(main: MainThread) -> UiTextFormattingViewControllerTextAlignment {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextAlignment.justified`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "justified", main_actor, available = "iOS 18.0")
    )]
    pub fn justified(main: MainThread) -> UiTextFormattingViewControllerTextAlignment {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextAlignment.natural`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "natural", main_actor, available = "iOS 18.0")
    )]
    pub fn natural(main: MainThread) -> UiTextFormattingViewControllerTextAlignment {
        main.never()
    }
}

/// `UIKit.UITextFormattingViewController.TextList`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UITextFormattingViewController.TextList",
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerTextList {
    pub(crate) absent: Absent,
}

impl Clone for UiTextFormattingViewControllerTextList {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTextFormattingViewControllerTextList {
    /// `UIKit.UITextFormattingViewController.TextList.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", main_actor, available = "iOS 18.0")
    )]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: &str,
    ) -> UiTextFormattingViewControllerTextList {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextList.disc`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disc", main_actor, available = "iOS 18.0")
    )]
    pub fn disc(main: MainThread) -> UiTextFormattingViewControllerTextList {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextList.hyphen`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hyphen", main_actor, available = "iOS 18.0")
    )]
    pub fn hyphen(main: MainThread) -> UiTextFormattingViewControllerTextList {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextList.decimal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "decimal", main_actor, available = "iOS 18.0")
    )]
    pub fn decimal(main: MainThread) -> UiTextFormattingViewControllerTextList {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.TextList.other`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "other", main_actor, available = "iOS 18.0")
    )]
    pub fn other(main: MainThread) -> UiTextFormattingViewControllerTextList {
        main.never()
    }
}

/// `UIKit.UITextGranularity`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITextGranularity"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextGranularity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "character"))]
    Character,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "word"))]
    Word,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sentence"))]
    Sentence,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "paragraph"))]
    Paragraph,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "line"))]
    Line,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "document"))]
    Document,
}

/// `UIKit.UITextInlinePredictionType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextInlinePredictionType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextInlinePredictionType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "no"))]
    No,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yes"))]
    Yes,
}
