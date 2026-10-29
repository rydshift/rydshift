// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UILexiconEntry`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UILexiconEntry", main_actor)
)]
pub struct UiLexiconEntry {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLexiconEntry {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLexiconEntry {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILexiconEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLexiconEntry> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLexiconEntry) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiLexiconEntry {
    /// `UIKit.UILexiconEntry.documentText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentText"))]
    pub fn document_text(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UILexiconEntry.userInput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userInput"))]
    pub fn user_input(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UILexiconEntry.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLexiconEntry {
        main.never()
    }
}

/// `UIKit.UIListContentConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIListContentConfiguration")
)]
pub struct UiListContentConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiListContentConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiListContentConfiguration {
    /// `UIKit.UIListContentConfiguration.cell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "cell()"))]
    pub fn cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.subtitleCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "subtitleCell()"))]
    pub fn subtitle_cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.valueCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "valueCell()"))]
    pub fn value_cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.header()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "header()"))]
    pub fn header(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.footer()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "footer()"))]
    pub fn footer(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.prominentInsetGroupedHeader()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "prominentInsetGroupedHeader()")
    )]
    pub fn prominent_inset_grouped_header(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.extraProminentInsetGroupedHeader()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "extraProminentInsetGroupedHeader()")
    )]
    pub fn extra_prominent_inset_grouped_header(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.accompaniedSidebarCell()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "accompaniedSidebarCell()")
    )]
    pub fn accompanied_sidebar_cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.accompaniedSidebarSubtitleCell()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "accompaniedSidebarSubtitleCell()")
    )]
    pub fn accompanied_sidebar_subtitle_cell(platform: Platform) -> UiListContentConfiguration {
        platform.never()
    }

    /// `UIKit.UIListContentConfiguration.updated(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updated(for:)"))]
    pub fn updated(&self, state: &AnyUiConfigurationState) -> UiListContentConfiguration {
        let _ = state;
        match self.absent {}
    }
}

impl UiListContentConfiguration {
    /// `UIKit.UIListContentConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&mut self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.imageProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageProperties"))]
    pub fn image_properties(&self) -> UiListContentConfigurationImageProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.imageProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageProperties", set))]
    pub fn set_image_properties(&mut self, value: &UiListContentConfigurationImageProperties) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText", set))]
    pub fn set_attributed_text(&mut self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.textProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textProperties"))]
    pub fn text_properties(&self) -> UiListContentConfigurationTextProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.textProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textProperties", set))]
    pub fn set_text_properties(&mut self, value: &UiListContentConfigurationTextProperties) {
        let _ = value;
        match self.absent {}
    }
}
