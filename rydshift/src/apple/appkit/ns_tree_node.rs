// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTreeNode`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTreeNode"))]
pub struct NsTreeNode {
    pub(crate) absent: Absent,
}

impl Clone for NsTreeNode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTreeNode {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTreeNode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTreeNode> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTreeNode) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTreeNode {
    /// `AppKit.NSTreeNode.init(representedObject:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(representedObject:)"))]
    pub fn with_represented_object(
        platform: Platform,
        model_object: Option<&NsObject>,
    ) -> NsTreeNode {
        let _ = model_object;
        platform.never()
    }

    /// `AppKit.NSTreeNode.indexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPath"))]
    pub fn index_path(&self) -> IndexPath {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.isLeaf`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeaf"))]
    pub fn is_leaf(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children"))]
    pub fn children(&self) -> Option<Vec<NsTreeNode>> {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.mutableChildren`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mutableChildren"))]
    pub fn mutable_children(&self) -> NsMutableArray {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.descendant(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "descendant(at:)"))]
    pub fn descendant(&self, index_path: &IndexPath) -> Option<NsTreeNode> {
        let _ = index_path;
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsTreeNode> {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.sort(with:recursively:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sort(with:recursively:)"))]
    pub fn sort(&self, sort_descriptors: &[&NsSortDescriptor], recursively: bool) {
        let _ = (sort_descriptors, recursively);
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTreeNode {
        platform.never()
    }
}

/// `AppKit.NSTypesetter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTypesetter"))]
pub struct NsTypesetter {
    pub(crate) absent: Absent,
}

impl Clone for NsTypesetter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTypesetter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTypesetter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTypesetter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTypesetter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTypesetter {
    /// `AppKit.NSTypesetter.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading"))]
    pub fn uses_font_leading(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading", set))]
    pub fn set_uses_font_leading(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior"))]
    pub fn typesetter_behavior(&self) -> NsLayoutManagerTypesetterBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior", set))]
    pub fn set_typesetter_behavior(&self, value: NsLayoutManagerTypesetterBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor", set))]
    pub fn set_hyphenation_factor(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding"))]
    pub fn line_fragment_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding", set))]
    pub fn set_line_fragment_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.substituteFont(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substituteFont(for:)"))]
    pub fn substitute_font(&self, original_font: &NsFont) -> NsFont {
        let _ = original_font;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.textTab(forGlyphLocation:writingDirection:maxLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textTab(forGlyphLocation:writingDirection:maxLocation:)")
    )]
    pub fn text_tab(
        &self,
        glyph_location: f64,
        direction: NsWritingDirection,
        max_location: f64,
    ) -> Option<NsTextTab> {
        let _ = (glyph_location, direction, max_location);
        match self.absent {}
    }
}
