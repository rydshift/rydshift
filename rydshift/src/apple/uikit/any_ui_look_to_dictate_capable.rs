// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UILookToDictateCapable`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UILookToDictateCapable")
)]
pub struct AnyUiLookToDictateCapable {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiLookToDictateCapable {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiLookToDictateCapable {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiLookToDictateCapable) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIManagedDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIManagedDocument", main_actor)
)]
pub struct UiManagedDocument {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiManagedDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiManagedDocument {
    /// The value as a `UIKit.UIDocument`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_document(&self) -> UiDocument {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIManagedDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiManagedDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiManagedDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiManagedDocument {
    /// `UIKit.UIManagedDocument.persistentStoreName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "persistentStoreName")
    )]
    pub fn persistent_store_name(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIManagedDocument.modelConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modelConfiguration"))]
    pub fn model_configuration(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIManagedDocument.modelConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modelConfiguration", set))]
    pub fn set_model_configuration(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIManagedDocument.persistentStoreType(forFileType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "persistentStoreType(forFileType:)")
    )]
    pub fn persistent_store_type(&self, file_type: &str) -> String {
        let _ = file_type;
        match self.absent {}
    }

    /// `UIKit.UIManagedDocument.readAdditionalContent(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "readAdditionalContent(from:)", throws)
    )]
    pub fn read_additional_content(&self, absolute_url: &Url) -> Result<(), Error> {
        let _ = absolute_url;
        match self.absent {}
    }

    /// `UIKit.UIManagedDocument.writeAdditionalContent(_:to:originalContentsURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writeAdditionalContent(_:to:originalContentsURL:)", throws)
    )]
    pub fn write_additional_content(
        &self,
        content: &NsObject,
        absolute_url: &Url,
        absolute_original_contents_url: Option<&Url>,
    ) -> Result<(), Error> {
        let _ = (content, absolute_url, absolute_original_contents_url);
        match self.absent {}
    }

    /// `UIKit.UIManagedDocument.init(fileURL:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileURL:)"))]
    pub fn with_file_url(main: MainThread, url: &Url) -> UiManagedDocument {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIManagedDocument.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiManagedDocument {
        main.never()
    }
}

/// `UIKit.UIMarkupTextPrintFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIMarkupTextPrintFormatter")
)]
pub struct UiMarkupTextPrintFormatter {
    pub(crate) absent: Absent,
}

impl Clone for UiMarkupTextPrintFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiMarkupTextPrintFormatter {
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

    /// The value, where `object` is a `UIKit.UIMarkupTextPrintFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiMarkupTextPrintFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiMarkupTextPrintFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiMarkupTextPrintFormatter {
    /// `UIKit.UIMarkupTextPrintFormatter.init(markupText:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(markupText:)"))]
    pub fn with_markup_text(platform: Platform, markup_text: &str) -> UiMarkupTextPrintFormatter {
        let _ = markup_text;
        platform.never()
    }

    /// `UIKit.UIMarkupTextPrintFormatter.markupText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markupText"))]
    pub fn markup_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIMarkupTextPrintFormatter.markupText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markupText", set))]
    pub fn set_markup_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIMarkupTextPrintFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiMarkupTextPrintFormatter {
        platform.never()
    }
}
