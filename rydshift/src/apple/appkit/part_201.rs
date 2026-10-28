// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImage {
    /// `AppKit.NSImage.touchBarTextStrikethroughTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextStrikethroughTemplateName")
    )]
    pub fn touch_bar_text_strikethrough_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarTextUnderlineTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarTextUnderlineTemplateName")
    )]
    pub fn touch_bar_text_underline_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarUserAddTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarUserAddTemplateName")
    )]
    pub fn touch_bar_user_add_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarUserGroupTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarUserGroupTemplateName")
    )]
    pub fn touch_bar_user_group_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarUserTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarUserTemplateName")
    )]
    pub fn touch_bar_user_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarVolumeDownTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarVolumeDownTemplateName")
    )]
    pub fn touch_bar_volume_down_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarVolumeUpTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarVolumeUpTemplateName")
    )]
    pub fn touch_bar_volume_up_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.touchBarPlayheadTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchBarPlayheadTemplateName")
    )]
    pub fn touch_bar_playhead_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsImage {
        platform.never()
    }

    /// `AppKit.NSImage.readableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "readableTypes(for:)"))]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }
}

impl NsImage {
    /// `AppKit.NSImage.readingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readingOptions(forType:pasteboard:)")
    )]
    pub fn reading_options(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardReadingOptions {
        let _ = (type_, pasteboard);
        platform.never()
    }

    /// `AppKit.NSImage.writableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writableTypes(for:)"))]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `AppKit.NSImage.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }

    /// `AppKit.NSImage.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSImage.readableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readableTypeIdentifiersForItemProvider")
    )]
    pub fn readable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSImage.object(withItemProviderData:typeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "object(withItemProviderData:typeIdentifier:)",
            throws
        )
    )]
    pub fn object(
        platform: Platform,
        data: &[u8],
        type_identifier: &str,
    ) -> Result<NsImage, Error> {
        let _ = (data, type_identifier);
        platform.never()
    }

    /// `AppKit.NSImage.writableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "writableTypeIdentifiersForItemProvider")
    )]
    pub fn writable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSImage.itemProviderVisibilityForRepresentation(withTypeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "itemProviderVisibilityForRepresentation(withTypeIdentifier:)"
        )
    )]
    pub fn item_provider_visibility_for_representation(
        platform: Platform,
        type_identifier: &str,
    ) -> NsItemProviderRepresentationVisibility {
        let _ = type_identifier;
        platform.never()
    }

    /// `AppKit.NSImage.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSImageAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImageAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignCenter"))]
    AlignCenter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignTop"))]
    AlignTop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignTopLeft"))]
    AlignTopLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignTopRight"))]
    AlignTopRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignLeft"))]
    AlignLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignBottom"))]
    AlignBottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignBottomLeft"))]
    AlignBottomLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignBottomRight"))]
    AlignBottomRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignRight"))]
    AlignRight,
}

/// `AppKit.NSImage.CacheMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImage.CacheMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageCacheMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bySize"))]
    BySize,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "never"))]
    Never,
}
