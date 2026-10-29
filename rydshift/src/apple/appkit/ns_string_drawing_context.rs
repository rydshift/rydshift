// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSStringDrawingContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSStringDrawingContext")
)]
pub struct NsStringDrawingContext {
    pub(crate) absent: Absent,
}

impl Clone for NsStringDrawingContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStringDrawingContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSStringDrawingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStringDrawingContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStringDrawingContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStringDrawingContext {
    /// `AppKit.NSStringDrawingContext.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor"))]
    pub fn minimum_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStringDrawingContext.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor", set))]
    pub fn set_minimum_scale_factor(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStringDrawingContext.actualScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "actualScaleFactor"))]
    pub fn actual_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSStringDrawingContext.totalBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "totalBounds"))]
    pub fn total_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSStringDrawingContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStringDrawingContext {
        platform.never()
    }
}

/// `Foundation.NSString.DrawingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSString.DrawingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStringDrawingOptions(pub isize);

impl std::ops::BitOr for NsStringDrawingOptions {
    type Output = NsStringDrawingOptions;

    fn bitor(self, other: NsStringDrawingOptions) -> NsStringDrawingOptions {
        NsStringDrawingOptions(self.0 | other.0)
    }
}

impl NsStringDrawingOptions {
    /// `Foundation.NSString.DrawingOptions.usesLineFragmentOrigin`.
    pub const USES_LINE_FRAGMENT_ORIGIN: NsStringDrawingOptions = NsStringDrawingOptions(1);

    /// `Foundation.NSString.DrawingOptions.usesFontLeading`.
    pub const USES_FONT_LEADING: NsStringDrawingOptions = NsStringDrawingOptions(2);

    /// `Foundation.NSString.DrawingOptions.usesDeviceMetrics`.
    pub const USES_DEVICE_METRICS: NsStringDrawingOptions = NsStringDrawingOptions(8);

    /// `Foundation.NSString.DrawingOptions.truncatesLastVisibleLine`.
    pub const TRUNCATES_LAST_VISIBLE_LINE: NsStringDrawingOptions = NsStringDrawingOptions(32);

    /// `Foundation.NSString.DrawingOptions.optionsResolvesNaturalAlignmentWithBaseWritingDirection`.
    pub const OPTIONS_RESOLVES_NATURAL_ALIGNMENT_WITH_BASE_WRITING_DIRECTION:
        NsStringDrawingOptions = NsStringDrawingOptions(512);
}

/// `AppKit.NSSuggestionItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSSuggestionItem"))]
pub struct NsSuggestionItem<SuggestionItemType> {
    pub(crate) absent: Absent,
    suggestion_item_type: PhantomData<SuggestionItemType>,
}

impl<SuggestionItemType> Clone for NsSuggestionItem<SuggestionItemType> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.suggestion_item_type;
        match self.absent {}
    }
}

impl<SuggestionItemType> NsSuggestionItem<SuggestionItemType> {
    /// `AppKit.NSSuggestionItem.representedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedValue"))]
    pub fn represented_value(&self) -> SuggestionItemType
    where
        SuggestionItemType: Copy,
    {
        match self.absent {}
    }

    /// Sets `AppKit.NSSuggestionItem.representedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedValue", set))]
    pub fn set_represented_value(&mut self, value: SuggestionItemType)
    where
        SuggestionItemType: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSuggestionItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSSuggestionItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSuggestionItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> AttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSSuggestionItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&mut self, value: &AttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSuggestionItem.secondaryTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryTitle"))]
    pub fn secondary_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSuggestionItem.secondaryTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryTitle", set))]
    pub fn set_secondary_title(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSuggestionItem.attributedSecondaryTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedSecondaryTitle"))]
    pub fn attributed_secondary_title(&self) -> Option<AttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSuggestionItem.attributedSecondaryTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedSecondaryTitle", set)
    )]
    pub fn set_attributed_secondary_title(&mut self, value: Option<&AttributedString>) {
        let _ = value;
        match self.absent {}
    }
}
