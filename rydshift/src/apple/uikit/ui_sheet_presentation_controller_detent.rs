// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISheetPresentationController.Detent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISheetPresentationController.Detent", main_actor)
)]
pub struct UiSheetPresentationControllerDetent {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSheetPresentationControllerDetent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSheetPresentationControllerDetent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISheetPresentationController.Detent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSheetPresentationControllerDetent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSheetPresentationControllerDetent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSheetPresentationControllerDetent {
    /// `UIKit.UISheetPresentationController.Detent.medium()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "medium()"))]
    pub fn medium(main: MainThread) -> UiSheetPresentationControllerDetent {
        main.never()
    }

    /// `UIKit.UISheetPresentationController.Detent.large()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "large()"))]
    pub fn large(main: MainThread) -> UiSheetPresentationControllerDetent {
        main.never()
    }

    /// `UIKit.UISheetPresentationController.Detent.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> UiSheetPresentationControllerDetentIdentifier {
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.Detent.backgroundEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundEffect", available = "iOS 26.1")
    )]
    pub fn background_effect(&self, since: SinceIos26_1) -> Option<UiVisualEffect> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.Detent.backgroundEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundEffect", set, available = "iOS 26.1")
    )]
    pub fn set_background_effect(&self, since: SinceIos26_1, value: Option<&UiVisualEffect>) {
        let _ = (since, value);
        match self.absent {}
    }
}

/// `UIKit.UISheetPresentationController.Detent.Identifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UISheetPresentationController.Detent.Identifier")
)]
pub struct UiSheetPresentationControllerDetentIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiSheetPresentationControllerDetentIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiSheetPresentationControllerDetentIdentifier {
    /// `UIKit.UISheetPresentationController.Detent.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> UiSheetPresentationControllerDetentIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UISheetPresentationController.Detent.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: &str,
    ) -> UiSheetPresentationControllerDetentIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UISheetPresentationController.Detent.Identifier.medium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "medium", main_actor))]
    pub fn medium(main: MainThread) -> UiSheetPresentationControllerDetentIdentifier {
        main.never()
    }

    /// `UIKit.UISheetPresentationController.Detent.Identifier.large`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "large", main_actor))]
    pub fn large(main: MainThread) -> UiSheetPresentationControllerDetentIdentifier {
        main.never()
    }
}

/// `any UIKit.UISheetPresentationControllerDetentResolutionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "UIKit.UISheetPresentationControllerDetentResolutionContext",
        main_actor
    )
)]
pub struct AnyUiSheetPresentationControllerDetentResolutionContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSheetPresentationControllerDetentResolutionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSheetPresentationControllerDetentResolutionContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(
        &self,
        other: &AnyUiSheetPresentationControllerDetentResolutionContext,
    ) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UISimpleTextPrintFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISimpleTextPrintFormatter")
)]
pub struct UiSimpleTextPrintFormatter {
    pub(crate) absent: Absent,
}

impl Clone for UiSimpleTextPrintFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiSimpleTextPrintFormatter {
    /// The value as a `UIKit.UIPrintFormatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_print_formatter(&self) -> UiPrintFormatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISimpleTextPrintFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSimpleTextPrintFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSimpleTextPrintFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
