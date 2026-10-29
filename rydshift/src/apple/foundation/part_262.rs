// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PresentationIntent {
    /// `Foundation.PresentationIntent.components`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "components"))]
    pub fn components(&self) -> Vec<PresentationIntentIntentType> {
        match self.absent {}
    }

    /// Sets `Foundation.PresentationIntent.components`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "components", set))]
    pub fn set_components(&mut self, value: &[&PresentationIntentIntentType]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.init(types:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(types:)"))]
    pub fn with_types(
        platform: Platform,
        types: &[&PresentationIntentIntentType],
    ) -> PresentationIntent {
        let _ = types;
        platform.never()
    }

    /// `Foundation.PresentationIntent.isValid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isValid"))]
    pub fn is_valid(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.indentationLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationLevel"))]
    pub fn indentation_level(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PresentationIntent.IntentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PresentationIntent.IntentType")
)]
pub struct PresentationIntentIntentType {
    pub(crate) absent: Absent,
}

impl Clone for PresentationIntentIntentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PresentationIntentIntentType {
    /// `Foundation.PresentationIntent.IntentType.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identity"))]
    pub fn identity(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.PresentationIntent.IntentType.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identity", set))]
    pub fn set_identity(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.IntentType.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.IntentType.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PresentationIntent.TableColumn`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PresentationIntent.TableColumn")
)]
pub struct PresentationIntentTableColumn {
    pub(crate) absent: Absent,
}

impl Clone for PresentationIntentTableColumn {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PresentationIntentTableColumn {
    /// `Foundation.PresentationIntent.TableColumn.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> PresentationIntentTableColumnAlignment {
        match self.absent {}
    }

    /// Sets `Foundation.PresentationIntent.TableColumn.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: PresentationIntentTableColumnAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.TableColumn.init(alignment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(alignment:)"))]
    pub fn with_alignment(
        platform: Platform,
        alignment: PresentationIntentTableColumnAlignment,
    ) -> PresentationIntentTableColumn {
        let _ = alignment;
        platform.never()
    }

    /// `Foundation.PresentationIntent.TableColumn.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PresentationIntent.TableColumn.Alignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.PresentationIntent.TableColumn.Alignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PresentationIntentTableColumnAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
}

/// `Foundation.Process`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.Process",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct Process {
    pub(crate) absent: Absent,
}

impl Clone for Process {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Process {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Process`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Process> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Process) -> bool {
        let _ = other;
        match self.absent {}
    }
}
