// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextStorageDirection {
    /// `UIKit.UITextStorageDirection.forward`.
    pub const FORWARD: UiTextStorageDirection = UiTextStorageDirection(0);

    /// `UIKit.UITextStorageDirection.backward`.
    pub const BACKWARD: UiTextStorageDirection = UiTextStorageDirection(1);
}

/// `UIKit.UITextView`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITextView", main_actor))]
pub struct UiTextView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextView {
    /// The value as a `UIKit.UIScrollView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scroll_view(&self) -> UiScrollView {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UITextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextView {
    /// `UIKit.UITextView.replaceAll(queryString:options:withText:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceAll(queryString:options:withText:)")
    )]
    pub fn replace_all(&self, query_string: &str, options: &UiTextSearchOptions, text: &str) {
        let _ = (query_string, options, text);
        match self.absent {}
    }

    /// `UIKit.UITextView.selectedRanges`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "selectedRanges",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn selected_ranges(&self, since: SinceIos26_0Catalyst26_0) -> Vec<NsRange> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.selectedRanges`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "selectedRanges",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_selected_ranges(&self, since: SinceIos26_0Catalyst26_0, value: &[NsRange]) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UITextView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiTextViewDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiTextViewDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<UiFont> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&UiFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> Option<UiColor> {
        match self.absent {}
    }
}

impl UiTextView {
    /// Sets `UIKit.UITextView.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment"))]
    pub fn text_alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment", set))]
    pub fn set_text_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable"))]
    pub fn is_selectable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable", set))]
    pub fn set_is_selectable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.dataDetectorTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataDetectorTypes"))]
    pub fn data_detector_types(&self) -> UiDataDetectorTypes {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.dataDetectorTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataDetectorTypes", set))]
    pub fn set_data_detector_types(&self, value: UiDataDetectorTypes) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes")
    )]
    pub fn allows_editing_text_attributes(&self) -> bool {
        match self.absent {}
    }
}
