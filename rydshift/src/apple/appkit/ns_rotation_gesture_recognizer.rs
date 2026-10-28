// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSRotationGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSRotationGestureRecognizer", main_actor)
)]
pub struct NsRotationGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsRotationGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsRotationGestureRecognizer {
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

    /// The value, where `object` is a `AppKit.NSRotationGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRotationGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRotationGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsRotationGestureRecognizer {
    /// `AppKit.NSRotationGestureRecognizer.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation"))]
    pub fn rotation(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRotationGestureRecognizer.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation", set))]
    pub fn set_rotation(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRotationGestureRecognizer.rotationInDegrees`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotationInDegrees"))]
    pub fn rotation_in_degrees(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRotationGestureRecognizer.rotationInDegrees`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotationInDegrees", set))]
    pub fn set_rotation_in_degrees(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRotationGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsRotationGestureRecognizer> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSRotationGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsRotationGestureRecognizer {
        main.never()
    }
}

/// `AppKit.NSRuleEditor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSRuleEditor", main_actor)
)]
pub struct NsRuleEditor {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsRuleEditor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsRuleEditor {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSRuleEditor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRuleEditor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRuleEditor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsRuleEditor {
    /// `AppKit.NSRuleEditor.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsRuleEditorDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsRuleEditorDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.formattingStringsFilename`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingStringsFilename"))]
    pub fn formatting_strings_filename(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.formattingStringsFilename`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "formattingStringsFilename", set)
    )]
    pub fn set_formatting_strings_filename(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.reloadCriteria()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadCriteria()"))]
    pub fn reload_criteria(&self) {
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.nestingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nestingMode"))]
    pub fn nesting_mode(&self) -> NsRuleEditorNestingMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.nestingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nestingMode", set))]
    pub fn set_nesting_mode(&self, value: NsRuleEditorNestingMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.rowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowHeight"))]
    pub fn row_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRuleEditor.rowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowHeight", set))]
    pub fn set_row_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRuleEditor.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }
}
