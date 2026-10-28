// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextContainer {
    /// Sets `UIKit.NSTextContainer.maximumNumberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfLines", set))]
    pub fn set_maximum_number_of_lines(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.isSimpleRectangularTextContainer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSimpleRectangularTextContainer")
    )]
    pub fn is_simple_rectangular_text_container(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.widthTracksTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthTracksTextView"))]
    pub fn width_tracks_text_view(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContainer.widthTracksTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthTracksTextView", set))]
    pub fn set_width_tracks_text_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.heightTracksTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightTracksTextView"))]
    pub fn height_tracks_text_view(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContainer.heightTracksTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightTracksTextView", set))]
    pub fn set_height_tracks_text_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager"))]
    pub fn layout_manager(&self) -> Option<NsLayoutManager> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContainer.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager", set))]
    pub fn set_layout_manager(&self, value: Option<&NsLayoutManager>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.replaceLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceLayoutManager(_:)"))]
    pub fn replace_layout_manager(&self, new_layout_manager: &NsLayoutManager) {
        let _ = new_layout_manager;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.exclusionPaths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exclusionPaths"))]
    pub fn exclusion_paths(&self) -> Vec<UiBezierPath> {
        match self.absent {}
    }
}

impl NsTextContainer {
    /// Sets `UIKit.NSTextContainer.exclusionPaths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exclusionPaths", set))]
    pub fn set_exclusion_paths(&self, value: &[&UiBezierPath]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextContainer {
        platform.never()
    }

    /// `UIKit.NSTextContainer.layoutOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutOrientation"))]
    pub fn layout_orientation(&self) -> NsLayoutManagerTextLayoutOrientation {
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSTextContainer.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSTextContentManager`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextContentManager"))]
pub struct NsTextContentManager {
    pub(crate) absent: Absent,
}

impl Clone for NsTextContentManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextContentManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextContentManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextContentManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextContentManager {
    /// `UIKit.NSTextContentManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextContentManager {
        platform.never()
    }

    /// `UIKit.NSTextContentManager.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextContentManager> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextContentManager.textLayoutManagers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManagers"))]
    pub fn text_layout_managers(&self) -> Vec<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextContentManager.addTextLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTextLayoutManager(_:)"))]
    pub fn add_text_layout_manager(&self, text_layout_manager: &NsTextLayoutManager) {
        let _ = text_layout_manager;
        match self.absent {}
    }

    /// `UIKit.NSTextContentManager.removeTextLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTextLayoutManager(_:)"))]
    pub fn remove_text_layout_manager(&self, text_layout_manager: &NsTextLayoutManager) {
        let _ = text_layout_manager;
        match self.absent {}
    }

    /// `UIKit.NSTextContentManager.primaryTextLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryTextLayoutManager"))]
    pub fn primary_text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContentManager.primaryTextLayoutManager`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "primaryTextLayoutManager", set)
    )]
    pub fn set_primary_text_layout_manager(&self, value: Option<&NsTextLayoutManager>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContentManager.textElements(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textElements(for:)"))]
    pub fn text_elements(&self, range: &NsTextRange) -> Vec<NsTextElement> {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.NSTextContentManager.hasEditingTransaction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasEditingTransaction"))]
    pub fn has_editing_transaction(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextContentManager.performEditingTransaction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performEditingTransaction(_:)", callback = "during")
    )]
    pub fn perform_editing_transaction(&self, transaction: Box<dyn FnMut()>) {
        let _ = transaction;
        match self.absent {}
    }
}
