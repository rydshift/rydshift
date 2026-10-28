// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSDraggingContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSDraggingContext"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDraggingContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "outsideApplication"))]
    OutsideApplication,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "withinApplication"))]
    WithinApplication,
}

/// `AppKit.NSDraggingFormation`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSDraggingFormation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDraggingFormation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pile"))]
    Pile,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "list"))]
    List,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stack"))]
    Stack,
}

/// `AppKit.NSDraggingImageComponent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDraggingImageComponent")
)]
pub struct NsDraggingImageComponent {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingImageComponent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDraggingImageComponent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDraggingImageComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDraggingImageComponent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDraggingImageComponent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDraggingImageComponent {
    /// `AppKit.NSDraggingImageComponent.init(key:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(key:)"))]
    pub fn with_key(
        platform: Platform,
        key: &NsDraggingItemImageComponentKey,
    ) -> NsDraggingImageComponent {
        let _ = key;
        platform.never()
    }

    /// `AppKit.NSDraggingImageComponent.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> NsDraggingItemImageComponentKey {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingImageComponent.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key", set))]
    pub fn set_key(&self, value: &NsDraggingItemImageComponentKey) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingImageComponent.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingImageComponent.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame", set))]
    pub fn set_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }
}

/// `AppKit.NSDraggingItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSDraggingItem"))]
pub struct NsDraggingItem {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDraggingItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDraggingItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDraggingItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDraggingItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDraggingItem {
    /// `AppKit.NSDraggingItem.draggingFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingFrame"))]
    pub fn dragging_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingItem.draggingFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingFrame", set))]
    pub fn set_dragging_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingItem.setDraggingFrame(_:contents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDraggingFrame(_:contents:)")
    )]
    pub fn set_dragging_frame_contents(&self, frame: CgRect, contents: Option<&NsObject>) {
        let _ = (frame, contents);
        match self.absent {}
    }

    /// `AppKit.NSDraggingItem.imageComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageComponents"))]
    pub fn image_components(&self) -> Option<Vec<NsDraggingImageComponent>> {
        match self.absent {}
    }
}

/// `AppKit.NSDraggingItemEnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDraggingItemEnumerationOptions")
)]
pub struct NsDraggingItemEnumerationOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingItemEnumerationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDraggingItemEnumerationOptions {
    /// `AppKit.NSDraggingItemEnumerationOptions.concurrent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "concurrent"))]
    pub fn concurrent(platform: Platform) -> NsDraggingItemEnumerationOptions {
        platform.never()
    }

    /// `AppKit.NSDraggingItemEnumerationOptions.clearNonenumeratedImages`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "clearNonenumeratedImages")
    )]
    pub fn clear_nonenumerated_images(platform: Platform) -> NsDraggingItemEnumerationOptions {
        platform.never()
    }
}

/// `AppKit.NSDraggingItem.ImageComponentKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDraggingItem.ImageComponentKey")
)]
pub struct NsDraggingItemImageComponentKey {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingItemImageComponentKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
