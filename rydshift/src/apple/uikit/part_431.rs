// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextFormattingViewControllerComponentKey {
    /// `UIKit.UITextFormattingViewController.ComponentKey.listStyles`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "listStyles", main_actor, available = "iOS 18.0")
    )]
    pub fn list_styles(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.textColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textColor", main_actor, available = "iOS 18.0")
    )]
    pub fn text_color(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.highlight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "highlight", main_actor, available = "iOS 18.0")
    )]
    pub fn highlight(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.ComponentKey.highlightPicker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "highlightPicker",
            main_actor,
            available = "iOS 18.0"
        )
    )]
    pub fn highlight_picker(main: MainThread) -> UiTextFormattingViewControllerComponentKey {
        main.never()
    }
}

/// `UIKit.UITextFormattingViewController.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UITextFormattingViewController.Configuration",
        main_actor,
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextFormattingViewControllerConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextFormattingViewControllerConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextFormattingViewController.Configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextFormattingViewControllerConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextFormattingViewControllerConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

/// `any UIKit.UITextFormattingViewController.Delegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "UIKit.UITextFormattingViewController.Delegate",
        main_actor,
        available = "iOS 18.0"
    )
)]
pub struct AnyUiTextFormattingViewControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextFormattingViewControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextFormattingViewControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextFormattingViewControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
