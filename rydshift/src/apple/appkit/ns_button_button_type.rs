// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSButton.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSButton.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsButtonButtonType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentaryLight"))]
    MomentaryLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pushOnPushOff"))]
    PushOnPushOff,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "toggle"))]
    Toggle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "switch"))]
    Switch,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "radio"))]
    Radio,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentaryChange"))]
    MomentaryChange,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "onOff"))]
    OnOff,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentaryPushIn"))]
    MomentaryPushIn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accelerator"))]
    Accelerator,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "multiLevelAccelerator"))]
    MultiLevelAccelerator,
}

/// `AppKit.NSButtonCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSButtonCell", main_actor)
)]
pub struct NsButtonCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsButtonCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsButtonCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSButtonCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsButtonCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsButtonCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsButtonCell {
    /// `AppKit.NSButtonCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsButtonCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSButtonCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsButtonCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSButtonCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsButtonCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSButtonCell.setButtonType(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setButtonType(_:)"))]
    pub fn set_button_type(&self, type_: NsButtonButtonType) {
        let _ = type_;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.highlightsBy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightsBy"))]
    pub fn highlights_by(&self) -> NsCellStyleMask {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.highlightsBy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightsBy", set))]
    pub fn set_highlights_by(&self, value: &NsCellStyleMask) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.showsStateBy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsStateBy"))]
    pub fn shows_state_by(&self) -> NsCellStyleMask {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.showsStateBy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsStateBy", set))]
    pub fn set_shows_state_by(&self, value: &NsCellStyleMask) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsButtonCell {
    /// `AppKit.NSButtonCell.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateTitle"))]
    pub fn alternate_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateTitle", set))]
    pub fn set_alternate_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.attributedAlternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedAlternateTitle"))]
    pub fn attributed_alternate_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.attributedAlternateTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedAlternateTitle", set)
    )]
    pub fn set_attributed_alternate_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage"))]
    pub fn alternate_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage", set))]
    pub fn set_alternate_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonCell.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition"))]
    pub fn image_position(&self) -> NsControlImagePosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonCell.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition", set))]
    pub fn set_image_position(&self, value: NsControlImagePosition) {
        let _ = value;
        match self.absent {}
    }
}
