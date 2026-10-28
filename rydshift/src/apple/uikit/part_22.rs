// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableParagraphStyle {
    /// `UIKit.NSMutableParagraphStyle.paragraphSpacingBefore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacingBefore"))]
    pub fn paragraph_spacing_before(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.paragraphSpacingBefore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "paragraphSpacingBefore", set)
    )]
    pub fn set_paragraph_spacing_before(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor", set))]
    pub fn set_hyphenation_factor(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.usesDefaultHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDefaultHyphenation"))]
    pub fn uses_default_hyphenation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.usesDefaultHyphenation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesDefaultHyphenation", set)
    )]
    pub fn set_uses_default_hyphenation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.tabStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStops"))]
    pub fn tab_stops(&self) -> Option<Vec<NsTextTab>> {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.tabStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStops", set))]
    pub fn set_tab_stops(&self, value: Option<&[&NsTextTab]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.defaultTabInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultTabInterval"))]
    pub fn default_tab_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.defaultTabInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultTabInterval", set))]
    pub fn set_default_tab_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// `UIKit.NSMutableParagraphStyle.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation", set)
    )]
    pub fn set_allows_default_tightening_for_truncation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy"))]
    pub fn line_break_strategy(&self) -> NsParagraphStyleLineBreakStrategy {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy", set))]
    pub fn set_line_break_strategy(&self, value: &NsParagraphStyleLineBreakStrategy) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.textLists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLists"))]
    pub fn text_lists(&self) -> Vec<NsTextList> {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.textLists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLists", set))]
    pub fn set_text_lists(&self, value: &[&NsTextList]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.addTabStop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTabStop(_:)"))]
    pub fn add_tab_stop(&self, an_object: &NsTextTab) {
        let _ = an_object;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.removeTabStop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTabStop(_:)"))]
    pub fn remove_tab_stop(&self, an_object: &NsTextTab) {
        let _ = an_object;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.setParagraphStyle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setParagraphStyle(_:)"))]
    pub fn set_paragraph_style(&self, obj: &NsParagraphStyle) {
        let _ = obj;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// Sets `UIKit.NSMutableParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableParagraphStyle> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSMutableParagraphStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableParagraphStyle {
        platform.never()
    }
}

/// `UIKit.NSParagraphStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSParagraphStyle"))]
pub struct NsParagraphStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsParagraphStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsParagraphStyle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSParagraphStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsParagraphStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsParagraphStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}
