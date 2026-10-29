// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPrinterDestination {
    /// `UIKit.UIPrinterDestination.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(main: MainThread, url: &Url) -> UiPrinterDestination {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIPrinterDestination.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Url {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrinterDestination.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&self, value: &Url) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrinterDestination.displayName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayName"))]
    pub fn display_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrinterDestination.displayName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayName", set))]
    pub fn set_display_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrinterDestination.txtRecord`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "txtRecord"))]
    pub fn txt_record(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrinterDestination.txtRecord`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "txtRecord", set))]
    pub fn set_txt_record(&self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrinterDestination.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPrinterDestination> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPrinterDestination.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPrinterDestination {
        main.never()
    }

    /// `UIKit.UIPrinterDestination.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl UiPrinterDestination {
    /// `UIKit.UIPrinterDestination.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UIPrinter.JobTypes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPrinter.JobTypes", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPrinterJobTypes(pub isize);

impl std::ops::BitOr for UiPrinterJobTypes {
    type Output = UiPrinterJobTypes;

    fn bitor(self, other: UiPrinterJobTypes) -> UiPrinterJobTypes {
        UiPrinterJobTypes(self.0 | other.0)
    }
}

impl UiPrinterJobTypes {
    /// `UIKit.UIPrinter.JobTypes.unknown`.
    pub const UNKNOWN: UiPrinterJobTypes = UiPrinterJobTypes(0);

    /// `UIKit.UIPrinter.JobTypes.document`.
    pub const DOCUMENT: UiPrinterJobTypes = UiPrinterJobTypes(1);

    /// `UIKit.UIPrinter.JobTypes.envelope`.
    pub const ENVELOPE: UiPrinterJobTypes = UiPrinterJobTypes(2);

    /// `UIKit.UIPrinter.JobTypes.label`.
    pub const LABEL: UiPrinterJobTypes = UiPrinterJobTypes(4);

    /// `UIKit.UIPrinter.JobTypes.photo`.
    pub const PHOTO: UiPrinterJobTypes = UiPrinterJobTypes(8);

    /// `UIKit.UIPrinter.JobTypes.receipt`.
    pub const RECEIPT: UiPrinterJobTypes = UiPrinterJobTypes(16);

    /// `UIKit.UIPrinter.JobTypes.roll`.
    pub const ROLL: UiPrinterJobTypes = UiPrinterJobTypes(32);

    /// `UIKit.UIPrinter.JobTypes.largeFormat`.
    pub const LARGE_FORMAT: UiPrinterJobTypes = UiPrinterJobTypes(64);

    /// `UIKit.UIPrinter.JobTypes.postcard`.
    pub const POSTCARD: UiPrinterJobTypes = UiPrinterJobTypes(128);
}

/// `UIKit.UIPrinterPickerController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPrinterPickerController", main_actor)
)]
pub struct UiPrinterPickerController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPrinterPickerController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPrinterPickerController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrinterPickerController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrinterPickerController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrinterPickerController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPrinterPickerController {
    /// `UIKit.UIPrinterPickerController.init(initiallySelectedPrinter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(initiallySelectedPrinter:)")
    )]
    pub fn with_initially_selected_printer(
        main: MainThread,
        printer: Option<&UiPrinter>,
    ) -> UiPrinterPickerController {
        let _ = printer;
        main.never()
    }

    /// `UIKit.UIPrinterPickerController.selectedPrinter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedPrinter"))]
    pub fn selected_printer(&self) -> Option<UiPrinter> {
        match self.absent {}
    }

    /// `UIKit.UIPrinterPickerController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPrinterPickerControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrinterPickerController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPrinterPickerControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrinterPickerController.dismiss(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismiss(animated:)"))]
    pub fn dismiss(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIPrinterPickerController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPrinterPickerController {
        main.never()
    }
}
