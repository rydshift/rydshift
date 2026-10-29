// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutGuide {
    /// `AppKit.NSLayoutGuide.bottomAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomAnchor"))]
    pub fn bottom_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.widthAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthAnchor"))]
    pub fn width_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.heightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightAnchor"))]
    pub fn height_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.centerXAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerXAnchor"))]
    pub fn center_x_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.centerYAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerYAnchor"))]
    pub fn center_y_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.hasAmbiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasAmbiguousLayout"))]
    pub fn has_ambiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.constraintsAffectingLayout(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraintsAffectingLayout(for:)")
    )]
    pub fn constraints_affecting_layout(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> Vec<NsLayoutConstraint> {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsLayoutGuide> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSLayoutGuide.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLayoutGuide {
        platform.never()
    }

    /// `AppKit.NSLayoutGuide.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSLayoutManager`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutManager"))]
pub struct NsLayoutManager {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLayoutManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// `AppKit.NSLayoutManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLayoutManager {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsLayoutManager> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSLayoutManager.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage"))]
    pub fn text_storage(&self) -> Option<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage", set))]
    pub fn set_text_storage(&self, value: Option<&NsTextStorage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.replaceTextStorage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceTextStorage(_:)"))]
    pub fn replace_text_storage(&self, new_text_storage: &NsTextStorage) {
        let _ = new_text_storage;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.textContainers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainers"))]
    pub fn text_containers(&self) -> Vec<NsTextContainer> {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.addTextContainer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTextContainer(_:)"))]
    pub fn add_text_container(&self, container: &NsTextContainer) {
        let _ = container;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.insertTextContainer(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertTextContainer(_:at:)"))]
    pub fn insert_text_container(&self, container: &NsTextContainer, index: isize) {
        let _ = (container, index);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.removeTextContainer(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTextContainer(at:)"))]
    pub fn remove_text_container(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.textContainerChangedGeometry(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textContainerChangedGeometry(_:)")
    )]
    pub fn text_container_changed_geometry(&self, container: &NsTextContainer) {
        let _ = container;
        match self.absent {}
    }
}
