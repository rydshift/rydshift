// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPrintInfo {
    /// `UIKit.UIPrintInfo.duplex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duplex"))]
    pub fn duplex(&self) -> UiPrintInfoDuplex {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInfo.duplex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duplex", set))]
    pub fn set_duplex(&self, value: UiPrintInfoDuplex) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInfo.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UIPrintInfo.Duplex`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPrintInfo.Duplex"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPrintInfoDuplex(pub isize);

impl UiPrintInfoDuplex {
    /// `UIKit.UIPrintInfo.Duplex.none`.
    pub const NONE: UiPrintInfoDuplex = UiPrintInfoDuplex(0);

    /// `UIKit.UIPrintInfo.Duplex.longEdge`.
    pub const LONG_EDGE: UiPrintInfoDuplex = UiPrintInfoDuplex(1);

    /// `UIKit.UIPrintInfo.Duplex.shortEdge`.
    pub const SHORT_EDGE: UiPrintInfoDuplex = UiPrintInfoDuplex(2);
}

/// `UIKit.UIPrintInfo.Orientation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPrintInfo.Orientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPrintInfoOrientation(pub isize);

impl UiPrintInfoOrientation {
    /// `UIKit.UIPrintInfo.Orientation.portrait`.
    pub const PORTRAIT: UiPrintInfoOrientation = UiPrintInfoOrientation(0);

    /// `UIKit.UIPrintInfo.Orientation.landscape`.
    pub const LANDSCAPE: UiPrintInfoOrientation = UiPrintInfoOrientation(1);
}

/// `UIKit.UIPrintInfo.OutputType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPrintInfo.OutputType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPrintInfoOutputType(pub isize);

impl UiPrintInfoOutputType {
    /// `UIKit.UIPrintInfo.OutputType.general`.
    pub const GENERAL: UiPrintInfoOutputType = UiPrintInfoOutputType(0);

    /// `UIKit.UIPrintInfo.OutputType.photo`.
    pub const PHOTO: UiPrintInfoOutputType = UiPrintInfoOutputType(1);

    /// `UIKit.UIPrintInfo.OutputType.grayscale`.
    pub const GRAYSCALE: UiPrintInfoOutputType = UiPrintInfoOutputType(2);

    /// `UIKit.UIPrintInfo.OutputType.photoGrayscale`.
    pub const PHOTO_GRAYSCALE: UiPrintInfoOutputType = UiPrintInfoOutputType(3);
}

/// `UIKit.UIPrintInteractionController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPrintInteractionController", main_actor)
)]
pub struct UiPrintInteractionController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPrintInteractionController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPrintInteractionController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrintInteractionController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrintInteractionController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrintInteractionController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPrintInteractionController {
    /// `UIKit.UIPrintInteractionController.isPrintingAvailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isPrintingAvailable")
    )]
    pub fn is_printing_available(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIPrintInteractionController.canPrint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canPrint(_:)"))]
    pub fn can_print_url(main: MainThread, url: &Url) -> bool {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIPrintInteractionController.canPrint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canPrint(_:)"))]
    pub fn can_print_u8(main: MainThread, data: &[u8]) -> bool {
        let _ = data;
        main.never()
    }

    /// `UIKit.UIPrintInteractionController.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> UiPrintInteractionController {
        main.never()
    }

    /// `UIKit.UIPrintInteractionController.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo"))]
    pub fn print_info(&self) -> Option<UiPrintInfo> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo", set))]
    pub fn set_print_info(&self, value: Option<&UiPrintInfo>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInteractionController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPrintInteractionControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPrintInteractionControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInteractionController.showsNumberOfCopies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsNumberOfCopies"))]
    pub fn shows_number_of_copies(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.showsNumberOfCopies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsNumberOfCopies", set))]
    pub fn set_shows_number_of_copies(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
