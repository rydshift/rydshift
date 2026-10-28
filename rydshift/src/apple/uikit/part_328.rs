// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

impl UiTextView {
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
    pub fn set_data_detector_types(&self, value: &UiDataDetectorTypes) {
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

    /// Sets `UIKit.UITextView.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes", set)
    )]
    pub fn set_allows_editing_text_attributes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }
}
