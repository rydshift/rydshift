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
}

/// `UIKit.UIPrinter.JobTypes`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIPrinter.JobTypes"))]
pub struct UiPrinterJobTypes {
    pub(crate) absent: Absent,
}

impl Clone for UiPrinterJobTypes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPrinterJobTypes {
    /// `UIKit.UIPrinter.JobTypes.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> UiPrinterJobTypes {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.unknown`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unknown", main_actor)
    )]
    pub fn unknown(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.document`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "document", main_actor)
    )]
    pub fn document(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.envelope`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "envelope", main_actor)
    )]
    pub fn envelope(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "label", main_actor))]
    pub fn label(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.photo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "photo", main_actor))]
    pub fn photo(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.receipt`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "receipt", main_actor)
    )]
    pub fn receipt(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.roll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "roll", main_actor))]
    pub fn roll(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.largeFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "largeFormat", main_actor)
    )]
    pub fn large_format(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }

    /// `UIKit.UIPrinter.JobTypes.postcard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "postcard", main_actor)
    )]
    pub fn postcard(main: MainThread) -> UiPrinterJobTypes {
        main.never()
    }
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
