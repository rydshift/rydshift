// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextFormattingViewController.ComponentGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UITextFormattingViewController.ComponentGroup",
        main_actor,
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerComponentGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextFormattingViewControllerComponentGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextFormattingViewControllerComponentGroup {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextFormattingViewController.ComponentGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextFormattingViewControllerComponentGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextFormattingViewControllerComponentGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextFormattingViewControllerComponentGroup {
    /// `UIKit.UITextFormattingViewController.ComponentGroup.group(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "group(_:)", available = "iOS 18.0")
    )]
    pub fn group(
        main: MainThread,
        components: &[&UiTextFormattingViewControllerComponent],
    ) -> UiTextFormattingViewControllerComponentGroup {
        let _ = components;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentGroup.components`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "components", available = "iOS 18.0")
    )]
    pub fn components(&self) -> Vec<UiTextFormattingViewControllerComponent> {
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.ComponentGroup.init(components:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(components:)", available = "iOS 18.0")
    )]
    pub fn with_components(
        main: MainThread,
        components: &[&UiTextFormattingViewControllerComponent],
    ) -> UiTextFormattingViewControllerComponentGroup {
        let _ = components;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentGroup.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "iOS 18.0")
    )]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiTextFormattingViewControllerComponentGroup> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UITextFormattingViewController.ComponentKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UITextFormattingViewController.ComponentKey",
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerComponentKey {
    pub(crate) absent: Absent,
}

impl Clone for UiTextFormattingViewControllerComponentKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTextFormattingViewControllerComponentKey {
    /// `UIKit.UITextFormattingViewController.ComponentKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", main_actor, available = "iOS 18.0")
    )]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: &str,
    ) -> UiTextFormattingViewControllerComponentKey {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.formattingStyles`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "formattingStyles",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn formatting_styles(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.fontAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "fontAttributes",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn font_attributes(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.fontPicker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fontPicker", main_actor, available = "iOS 18.0")
    )]
    pub fn font_picker(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.fontSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fontSize", main_actor, available = "iOS 18.0")
    )]
    pub fn font_size(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.fontPointSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "fontPointSize",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn font_point_size(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.textAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textAlignment",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn text_alignment(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.textAlignmentAndJustification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textAlignmentAndJustification",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn text_alignment_and_justification(
        main: MainThread,
    ) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.textIndentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textIndentation",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn text_indentation(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.lineHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "lineHeight", main_actor, available = "iOS 18.0")
    )]
    pub fn line_height(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }
}
