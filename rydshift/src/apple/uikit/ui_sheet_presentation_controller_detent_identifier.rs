// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiSimpleTextPrintFormatter {
    /// `UIKit.UISimpleTextPrintFormatter.init(text:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(text:)"))]
    pub fn with_text(platform: Platform, text: &str) -> UiSimpleTextPrintFormatter {
        let _ = text;
        platform.never()
    }

    /// `UIKit.UISimpleTextPrintFormatter.init(attributedText:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedText:)"))]
    pub fn with_attributed_text(
        platform: Platform,
        attributed_text: &NsAttributedString,
    ) -> UiSimpleTextPrintFormatter {
        let _ = attributed_text;
        platform.never()
    }

    /// `UIKit.UISimpleTextPrintFormatter.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISimpleTextPrintFormatter.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText", set))]
    pub fn set_attributed_text(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISimpleTextPrintFormatter.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<UiFont> {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&UiFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISimpleTextPrintFormatter.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSimpleTextPrintFormatter {
    /// `UIKit.UISimpleTextPrintFormatter.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment"))]
    pub fn text_alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment", set))]
    pub fn set_text_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISimpleTextPrintFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiSimpleTextPrintFormatter {
        platform.never()
    }
}
