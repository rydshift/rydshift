// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDevice.BatteryState`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIDevice.BatteryState"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDeviceBatteryState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unplugged"))]
    Unplugged,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "charging"))]
    Charging,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "full"))]
    Full,
}

/// `UIKit.UIDeviceOrientation`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIDeviceOrientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDeviceOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "portrait"))]
    Portrait,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "portraitUpsideDown"))]
    PortraitUpsideDown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landscapeLeft"))]
    LandscapeLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landscapeRight"))]
    LandscapeRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "faceUp"))]
    FaceUp,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "faceDown"))]
    FaceDown,
}

/// `UIKit.UIDictationPhrase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDictationPhrase", main_actor)
)]
pub struct UiDictationPhrase {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDictationPhrase {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDictationPhrase {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDictationPhrase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDictationPhrase> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDictationPhrase) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDictationPhrase {
    /// `UIKit.UIDictationPhrase.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDictationPhrase.alternativeInterpretations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alternativeInterpretations")
    )]
    pub fn alternative_interpretations(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `UIKit.UIDictationPhrase.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDictationPhrase {
        main.never()
    }
}

/// `UIKit.UIDisplayGamut`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIDisplayGamut"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDisplayGamut {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "SRGB"))]
    Srgb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "P3"))]
    P3,
}

/// `UIKit.UIDocument`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIDocument"))]
pub struct UiDocument {
    pub(crate) absent: Absent,
}

impl Clone for UiDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDocument {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDocument {
    /// `UIKit.UIDocument.init(fileURL:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileURL:)"))]
    pub fn with_file_url(platform: Platform, url: &Url) -> UiDocument {
        let _ = url;
        platform.never()
    }

    /// `UIKit.UIDocument.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL"))]
    pub fn file_url(&self) -> Url {
        match self.absent {}
    }

    /// `UIKit.UIDocument.localizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedName"))]
    pub fn localized_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDocument.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType"))]
    pub fn file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIDocument.fileModificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileModificationDate"))]
    pub fn file_modification_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocument.fileModificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileModificationDate", set))]
    pub fn set_file_modification_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocument.documentState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentState"))]
    pub fn document_state(&self) -> UiDocumentState {
        match self.absent {}
    }

    /// `UIKit.UIDocument.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress"))]
    pub fn progress(&self) -> Option<Progress> {
        match self.absent {}
    }

    /// `UIKit.UIDocument.load(fromContents:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "load(fromContents:ofType:)", throws)
    )]
    pub fn load(&self, contents: &NsObject, type_name: Option<&str>) -> Result<(), Error> {
        let _ = (contents, type_name);
        match self.absent {}
    }

    /// `UIKit.UIDocument.disableEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "disableEditing()"))]
    pub fn disable_editing(&self) {
        match self.absent {}
    }
}
