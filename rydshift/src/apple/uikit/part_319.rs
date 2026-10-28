// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableView {
    /// `UIKit.UITableView.dragInteractionEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dragInteractionEnabled"))]
    pub fn drag_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.dragInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "dragInteractionEnabled", set)
    )]
    pub fn set_drag_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.hasActiveDrag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasActiveDrag"))]
    pub fn has_active_drag(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITableView.hasActiveDrop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasActiveDrop"))]
    pub fn has_active_drop(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITableView.contentHuggingElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentHuggingElements"))]
    pub fn content_hugging_elements(&self) -> UiTableViewContentHuggingElements {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.contentHuggingElements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentHuggingElements", set)
    )]
    pub fn set_content_hugging_elements(&self, value: &UiTableViewContentHuggingElements) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.indexSearch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "indexSearch"))]
    pub fn index_search(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UITableView.automaticDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automaticDimension"))]
    pub fn automatic_dimension(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UITableView.selectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionDidChangeNotification")
    )]
    pub fn selection_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITableView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTableView {
        let _ = frame;
        main.never()
    }
}

impl UiTableView {
    /// `UIKit.UITableView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableView {
        main.never()
    }

    /// `UIKit.UITableView.presentationSectionIndex(forDataSourceSectionIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationSectionIndex(forDataSourceSectionIndex:)")
    )]
    pub fn presentation_section_index(&self, data_source_section_index: isize) -> isize {
        let _ = data_source_section_index;
        match self.absent {}
    }

    /// `UIKit.UITableView.dataSourceSectionIndex(forPresentationSectionIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dataSourceSectionIndex(forPresentationSectionIndex:)")
    )]
    pub fn data_source_section_index(&self, presentation_section_index: isize) -> isize {
        let _ = presentation_section_index;
        match self.absent {}
    }

    /// `UIKit.UITableView.presentationIndexPath(forDataSourceIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationIndexPath(forDataSourceIndexPath:)")
    )]
    pub fn presentation_index_path(
        &self,
        data_source_index_path: Option<&IndexPath>,
    ) -> Option<IndexPath> {
        let _ = data_source_index_path;
        match self.absent {}
    }

    /// `UIKit.UITableView.dataSourceIndexPath(forPresentationIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dataSourceIndexPath(forPresentationIndexPath:)")
    )]
    pub fn data_source_index_path(
        &self,
        presentation_index_path: Option<&IndexPath>,
    ) -> Option<IndexPath> {
        let _ = presentation_index_path;
        match self.absent {}
    }

    /// `UIKit.UITableView.performUsingPresentationValues(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performUsingPresentationValues(_:)", callback = "during")
    )]
    pub fn perform_using_presentation_values(&self, actions_to_translate: Box<dyn FnMut()>) {
        let _ = actions_to_translate;
        match self.absent {}
    }

    /// `UIKit.UITableView.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UITableViewCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewCell", main_actor)
)]
pub struct UiTableViewCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewCell {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
