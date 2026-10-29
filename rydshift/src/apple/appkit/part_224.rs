// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImage {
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
}

impl NsImage {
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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImageAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageAlignment(pub usize);

impl NsImageAlignment {
    /// `AppKit.NSImageAlignment.alignCenter`.
    pub const ALIGN_CENTER: NsImageAlignment = NsImageAlignment(0);

    /// `AppKit.NSImageAlignment.alignTop`.
    pub const ALIGN_TOP: NsImageAlignment = NsImageAlignment(1);

    /// `AppKit.NSImageAlignment.alignTopLeft`.
    pub const ALIGN_TOP_LEFT: NsImageAlignment = NsImageAlignment(2);

    /// `AppKit.NSImageAlignment.alignTopRight`.
    pub const ALIGN_TOP_RIGHT: NsImageAlignment = NsImageAlignment(3);

    /// `AppKit.NSImageAlignment.alignLeft`.
    pub const ALIGN_LEFT: NsImageAlignment = NsImageAlignment(4);

    /// `AppKit.NSImageAlignment.alignBottom`.
    pub const ALIGN_BOTTOM: NsImageAlignment = NsImageAlignment(5);

    /// `AppKit.NSImageAlignment.alignBottomLeft`.
    pub const ALIGN_BOTTOM_LEFT: NsImageAlignment = NsImageAlignment(6);

    /// `AppKit.NSImageAlignment.alignBottomRight`.
    pub const ALIGN_BOTTOM_RIGHT: NsImageAlignment = NsImageAlignment(7);

    /// `AppKit.NSImageAlignment.alignRight`.
    pub const ALIGN_RIGHT: NsImageAlignment = NsImageAlignment(8);
}

/// `AppKit.NSImage.CacheMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImage.CacheMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageCacheMode(pub usize);

impl NsImageCacheMode {
    /// `AppKit.NSImage.CacheMode.default`.
    pub const DEFAULT: NsImageCacheMode = NsImageCacheMode(0);

    /// `AppKit.NSImage.CacheMode.always`.
    pub const ALWAYS: NsImageCacheMode = NsImageCacheMode(1);

    /// `AppKit.NSImage.CacheMode.bySize`.
    pub const BY_SIZE: NsImageCacheMode = NsImageCacheMode(2);

    /// `AppKit.NSImage.CacheMode.never`.
    pub const NEVER: NsImageCacheMode = NsImageCacheMode(3);
}

/// `AppKit.NSImageCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSImageCell", main_actor)
)]
pub struct NsImageCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsImageCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsImageCell {
    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSImageCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsImageCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsImageCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
