// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCellHitResult {
    /// `AppKit.NSCell.HitResult.contentArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentArea", main_actor)
    )]
    pub fn content_area(main: MainThread) -> NsCellHitResult {
        main.never()
    }

    /// `AppKit.NSCell.HitResult.editableTextArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "editableTextArea", main_actor)
    )]
    pub fn editable_text_area(main: MainThread) -> NsCellHitResult {
        main.never()
    }

    /// `AppKit.NSCell.HitResult.trackableArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "trackableArea", main_actor)
    )]
    pub fn trackable_area(main: MainThread) -> NsCellHitResult {
        main.never()
    }
}

/// `AppKit.NSCell.StyleMask`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSCell.StyleMask"))]
pub struct NsCellStyleMask {
    pub(crate) absent: Absent,
}

impl Clone for NsCellStyleMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCellStyleMask {
    /// `AppKit.NSCell.StyleMask.contentsCellMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentsCellMask", main_actor)
    )]
    pub fn contents_cell_mask(main: MainThread) -> NsCellStyleMask {
        main.never()
    }

    /// `AppKit.NSCell.StyleMask.pushInCellMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pushInCellMask", main_actor)
    )]
    pub fn push_in_cell_mask(main: MainThread) -> NsCellStyleMask {
        main.never()
    }

    /// `AppKit.NSCell.StyleMask.changeGrayCellMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "changeGrayCellMask", main_actor)
    )]
    pub fn change_gray_cell_mask(main: MainThread) -> NsCellStyleMask {
        main.never()
    }

    /// `AppKit.NSCell.StyleMask.changeBackgroundCellMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "changeBackgroundCellMask", main_actor)
    )]
    pub fn change_background_cell_mask(main: MainThread) -> NsCellStyleMask {
        main.never()
    }
}

/// `AppKit.NSCharacterCollection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSCharacterCollection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCharacterCollection {
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "identityMappingCharacterCollection")
    )]
    IdentityMappingCharacterCollection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "adobeCNS1CharacterCollection"))]
    AdobeCns1CharacterCollection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "adobeGB1CharacterCollection"))]
    AdobeGb1CharacterCollection,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "adobeJapan1CharacterCollection")
    )]
    AdobeJapan1CharacterCollection,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "adobeJapan2CharacterCollection")
    )]
    AdobeJapan2CharacterCollection,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "adobeKorea1CharacterCollection")
    )]
    AdobeKorea1CharacterCollection,
}

/// `AppKit.NSClickGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSClickGestureRecognizer", main_actor)
)]
pub struct NsClickGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsClickGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsClickGestureRecognizer {
    /// The value as a `AppKit.NSGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_gesture_recognizer(&self) -> NsGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSClickGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsClickGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsClickGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsClickGestureRecognizer {
    /// `AppKit.NSClickGestureRecognizer.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask"))]
    pub fn button_mask(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSClickGestureRecognizer.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask", set))]
    pub fn set_button_mask(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClickGestureRecognizer.numberOfClicksRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfClicksRequired"))]
    pub fn number_of_clicks_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSClickGestureRecognizer.numberOfClicksRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfClicksRequired", set)
    )]
    pub fn set_number_of_clicks_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClickGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTouchesRequired"))]
    pub fn number_of_touches_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSClickGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfTouchesRequired", set)
    )]
    pub fn set_number_of_touches_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClickGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsClickGestureRecognizer> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSClickGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsClickGestureRecognizer {
        main.never()
    }
}
