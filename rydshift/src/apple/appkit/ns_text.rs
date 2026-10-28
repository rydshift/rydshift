// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSText`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSText", main_actor))]
pub struct NsText {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsText {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsText {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsText> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsText) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsText {
    /// `AppKit.NSText.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsText {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSText.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsText> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSText.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string", set))]
    pub fn set_string(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.replaceCharacters(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceCharacters(in:with:)"))]
    pub fn replace_characters_in_with(&self, range: NsRange, string: &str) {
        let _ = (range, string);
        match self.absent {}
    }

    /// `AppKit.NSText.replaceCharacters(in:withRTF:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceCharacters(in:withRTF:)")
    )]
    pub fn replace_characters_in_with_rtf(&self, range: NsRange, rtf_data: &[u8]) {
        let _ = (range, rtf_data);
        match self.absent {}
    }

    /// `AppKit.NSText.replaceCharacters(in:withRTFD:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceCharacters(in:withRTFD:)")
    )]
    pub fn replace_characters_in_with_rtfd(&self, range: NsRange, rtfd_data: &[u8]) {
        let _ = (range, rtfd_data);
        match self.absent {}
    }

    /// `AppKit.NSText.rtf(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rtf(from:)"))]
    pub fn rtf(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSText.rtfd(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rtfd(from:)"))]
    pub fn rtfd(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSText.writeRTFD(toFile:atomically:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writeRTFD(toFile:atomically:)")
    )]
    pub fn write_rtfd(&self, path: &str, flag: bool) -> bool {
        let _ = (path, flag);
        match self.absent {}
    }
}

impl NsText {
    /// `AppKit.NSText.readRTFD(fromFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "readRTFD(fromFile:)"))]
    pub fn read_rtfd(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `AppKit.NSText.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable"))]
    pub fn is_selectable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable", set))]
    pub fn set_is_selectable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.isRichText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRichText"))]
    pub fn is_rich_text(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSText.isRichText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRichText", set))]
    pub fn set_is_rich_text(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSText.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics"))]
    pub fn imports_graphics(&self) -> bool {
        match self.absent {}
    }
}
