// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UITextFormattingCoordinatorDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextFormattingCoordinatorDelegate", main_actor)
)]
pub struct AnyUiTextFormattingCoordinatorDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextFormattingCoordinatorDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextFormattingCoordinatorDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextFormattingCoordinatorDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextFormattingViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UITextFormattingViewController",
        main_actor,
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextFormattingViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextFormattingViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextFormattingViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextFormattingViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextFormattingViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
