// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextFormattingViewController {
    /// `UIKit.UITextFormattingViewController.formattingDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "formattingDescriptor", available = "iOS 18.0")
    )]
    pub fn formatting_descriptor(
        &self,
    ) -> Option<UiTextFormattingViewControllerFormattingDescriptor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextFormattingViewController.formattingDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "formattingDescriptor", set, available = "iOS 18.0")
    )]
    pub fn set_formatting_descriptor(
        &self,
        value: Option<&UiTextFormattingViewControllerFormattingDescriptor>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.configuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "configuration", available = "iOS 18.0")
    )]
    pub fn configuration(&self) -> UiTextFormattingViewControllerConfiguration {
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0")
    )]
    pub fn new(main: MainThread) -> UiTextFormattingViewController {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.init(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(configuration:)", available = "iOS 18.0")
    )]
    pub fn with_configuration(
        main: MainThread,
        configuration: &UiTextFormattingViewControllerConfiguration,
    ) -> UiTextFormattingViewController {
        let _ = configuration;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.init(nibName:bundle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(nibName:bundle:)", available = "iOS 18.0")
    )]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiTextFormattingViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "iOS 18.0")
    )]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTextFormattingViewController> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UITextFormattingViewController.Component`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UITextFormattingViewController.Component",
        main_actor,
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewControllerComponent {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextFormattingViewControllerComponent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextFormattingViewControllerComponent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextFormattingViewController.Component`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextFormattingViewControllerComponent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextFormattingViewControllerComponent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextFormattingViewControllerComponent {
    /// `UIKit.UITextFormattingViewController.Component.componentKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "componentKey", available = "iOS 18.0")
    )]
    pub fn component_key(&self) -> UiTextFormattingViewControllerComponentKey {
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.Component.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "iOS 18.0")
    )]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiTextFormattingViewControllerComponent> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Component.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0")
    )]
    pub fn new(main: MainThread) -> UiTextFormattingViewControllerComponent {
        main.never()
    }

    /// `UIKit.UITextFormattingViewController.Component.encode(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(with:)", available = "iOS 18.0")
    )]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UITextFormattingViewController.Component.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding", available = "iOS 18.0")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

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
