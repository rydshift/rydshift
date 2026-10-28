// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextAlternatives {
    /// `AppKit.NSTextAlternatives.init(primaryString:alternativeStrings:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(primaryString:alternativeStrings:)")
    )]
    pub fn with_primary_string_alternative_strings(
        platform: Platform,
        primary_string: &str,
        alternative_strings: &[&str],
    ) -> NsTextAlternatives {
        let _ = (primary_string, alternative_strings);
        platform.never()
    }

    /// `AppKit.NSTextAlternatives.primaryString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryString"))]
    pub fn primary_string(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSTextAlternatives.alternativeStrings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternativeStrings"))]
    pub fn alternative_strings(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSTextAlternatives.noteSelectedAlternativeString(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "noteSelectedAlternativeString(_:)")
    )]
    pub fn note_selected_alternative_string(&self, alternative_string: &str) {
        let _ = alternative_string;
        match self.absent {}
    }

    /// `AppKit.NSTextAlternatives.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextAlternatives> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextAlternatives.selectedAlternativeStringNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedAlternativeStringNotification")
    )]
    pub fn selected_alternative_string_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSTextAlternatives.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextAlternatives {
        platform.never()
    }

    /// `AppKit.NSTextAlternatives.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextAlternatives.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSTextAttachment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextAttachment"))]
pub struct NsTextAttachment {
    pub(crate) absent: Absent,
}

impl Clone for NsTextAttachment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextAttachment {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextAttachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextAttachment> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextAttachment) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextAttachment {
    /// `AppKit.NSTextAttachment.init(data:ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:ofType:)"))]
    pub fn with_data_of_type(
        platform: Platform,
        content_data: Option<&[u8]>,
        uti: Option<&str>,
    ) -> NsTextAttachment {
        let _ = (content_data, uti);
        platform.never()
    }

    /// `AppKit.NSTextAttachment.init(fileWrapper:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileWrapper:)"))]
    pub fn with_file_wrapper(
        platform: Platform,
        file_wrapper: Option<&FileWrapper>,
    ) -> NsTextAttachment {
        let _ = file_wrapper;
        platform.never()
    }

    /// `AppKit.NSTextAttachment.contents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contents"))]
    pub fn contents(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.contents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contents", set))]
    pub fn set_contents(&self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType"))]
    pub fn file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType", set))]
    pub fn set_file_type(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextAttachment.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextAttachment.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds", set))]
    pub fn set_bounds(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }
}
