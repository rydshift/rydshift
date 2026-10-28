// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSExtensionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSExtensionContext")
)]
pub struct NsExtensionContext {
    pub(crate) absent: Absent,
}

impl Clone for NsExtensionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsExtensionContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSExtensionContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsExtensionContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsExtensionContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsExtensionContext {
    /// `Foundation.NSExtensionContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsExtensionContext {
        platform.never()
    }
}

/// `Foundation.NSExtensionItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSExtensionItem"))]
pub struct NsExtensionItem {
    pub(crate) absent: Absent,
}

impl Clone for NsExtensionItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsExtensionItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSExtensionItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsExtensionItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsExtensionItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsExtensionItem {
    /// `Foundation.NSExtensionItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `Foundation.NSExtensionItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSExtensionItem.attributedContentText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedContentText"))]
    pub fn attributed_content_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `Foundation.NSExtensionItem.attributedContentText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedContentText", set)
    )]
    pub fn set_attributed_content_text(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSExtensionItem.attachments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachments"))]
    pub fn attachments(&self) -> Option<Vec<NsItemProvider>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSExtensionItem.attachments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachments", set))]
    pub fn set_attachments(&self, value: Option<&[&NsItemProvider]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSExtensionItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsExtensionItem> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSExtensionItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsExtensionItem {
        platform.never()
    }
}

/// `Foundation.NSFastEnumerationIterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSFastEnumerationIterator")
)]
pub struct NsFastEnumerationIterator {
    pub(crate) absent: Absent,
}

impl Clone for NsFastEnumerationIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.NSFastEnumerationState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSFastEnumerationState")
)]
pub struct NsFastEnumerationState {
    pub(crate) absent: Absent,
}

impl Clone for NsFastEnumerationState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFastEnumerationState {
    /// `Foundation.NSFastEnumerationState.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFastEnumerationState {
        platform.never()
    }
}

/// `Foundation.NSFileAccessIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSFileAccessIntent")
)]
pub struct NsFileAccessIntent {
    pub(crate) absent: Absent,
}

impl Clone for NsFileAccessIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFileAccessIntent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSFileAccessIntent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFileAccessIntent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFileAccessIntent) -> bool {
        let _ = other;
        match self.absent {}
    }
}
