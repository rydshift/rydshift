// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextLineFragment {
    /// `UIKit.NSTextLineFragment.init(attributedString:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedString:range:)"))]
    pub fn with_attributed_string_range(
        platform: Platform,
        attributed_string: &NsAttributedString,
        range: NsRange,
    ) -> NsTextLineFragment {
        let _ = (attributed_string, range);
        platform.never()
    }

    /// `UIKit.NSTextLineFragment.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, a_decoder: &NsCoder) -> Option<NsTextLineFragment> {
        let _ = a_decoder;
        platform.never()
    }

    /// `UIKit.NSTextLineFragment.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString"))]
    pub fn attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `UIKit.NSTextLineFragment.characterRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characterRange"))]
    pub fn character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `UIKit.NSTextLineFragment.typographicBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typographicBounds"))]
    pub fn typographic_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.NSTextLineFragment.glyphOrigin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "glyphOrigin"))]
    pub fn glyph_origin(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.NSTextLineFragment.draw(at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(at:in:)"))]
    pub fn draw(&self, point: CgPoint, context: &CgContext) {
        let _ = (point, context);
        match self.absent {}
    }

    /// `UIKit.NSTextLineFragment.locationForCharacter(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locationForCharacter(at:)"))]
    pub fn location_for_character(&self, index: isize) -> CgPoint {
        let _ = index;
        match self.absent {}
    }

    /// `UIKit.NSTextLineFragment.characterIndex(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "characterIndex(for:)"))]
    pub fn character_index(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.NSTextLineFragment.fractionOfDistanceThroughGlyph(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fractionOfDistanceThroughGlyph(for:)")
    )]
    pub fn fraction_of_distance_through_glyph(&self, point: CgPoint) -> f64 {
        let _ = point;
        match self.absent {}
    }
}

impl NsTextLineFragment {
    /// `UIKit.NSTextLineFragment.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextLineFragment {
        platform.never()
    }

    /// `UIKit.NSTextLineFragment.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSTextLineFragment.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSTextList`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextList"))]
pub struct NsTextList {
    pub(crate) absent: Absent,
}

impl Clone for NsTextList {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextList {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextList> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextList) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextList {
    /// `UIKit.NSTextList.init(markerFormat:options:startingItemNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(markerFormat:options:startingItemNumber:)")
    )]
    pub fn with_marker_format_options_starting_item_number(
        platform: Platform,
        marker_format: &NsTextListMarkerFormat,
        options: NsTextListOptions,
        starting_item_number: isize,
    ) -> NsTextList {
        let _ = (marker_format, options, starting_item_number);
        platform.never()
    }

    /// `UIKit.NSTextList.init(markerFormat:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(markerFormat:options:)"))]
    pub fn with_marker_format_options(
        platform: Platform,
        marker_format: &NsTextListMarkerFormat,
        options: isize,
    ) -> NsTextList {
        let _ = (marker_format, options);
        platform.never()
    }

    /// `UIKit.NSTextList.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextList> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextList.markerFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markerFormat"))]
    pub fn marker_format(&self) -> NsTextListMarkerFormat {
        match self.absent {}
    }

    /// `UIKit.NSTextList.listOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "listOptions"))]
    pub fn list_options(&self) -> NsTextListOptions {
        match self.absent {}
    }

    /// `UIKit.NSTextList.startingItemNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startingItemNumber"))]
    pub fn starting_item_number(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextList.startingItemNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startingItemNumber", set))]
    pub fn set_starting_item_number(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextList.isOrdered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOrdered"))]
    pub fn is_ordered(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextList.marker(forItemNumber:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "marker(forItemNumber:)"))]
    pub fn marker(&self, item_number: isize) -> String {
        let _ = item_number;
        match self.absent {}
    }

    /// `UIKit.NSTextList.includesTextListMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "includesTextListMarkers",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn includes_text_list_markers(platform: Platform, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        platform.never()
    }
}
