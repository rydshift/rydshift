// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableArray {
    /// `Foundation.NSMutableArray.filter(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "filter(using:)"))]
    pub fn filter(&self, predicate: &NsPredicate) {
        let _ = predicate;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeLastObject()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLastObject()"))]
    pub fn remove_last_object(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObject(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(at:)"))]
    pub fn remove_object(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableArray {
        platform.never()
    }

    /// `Foundation.NSMutableArray.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, num_items: isize) -> NsMutableArray {
        let _ = num_items;
        platform.never()
    }

    /// `Foundation.NSMutableArray.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableArray> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableArray.exchangeObject(at:withObjectAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "exchangeObject(at:withObjectAt:)")
    )]
    pub fn exchange_object(&self, idx_1: isize, idx_2: isize) {
        let _ = (idx_1, idx_2);
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeAllObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllObjects()"))]
    pub fn remove_all_objects(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObjects(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObjects(in:)"))]
    pub fn remove_objects_in(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObjects(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObjects(at:)"))]
    pub fn remove_objects_at(&self, indexes: &IndexSet) {
        let _ = indexes;
        match self.absent {}
    }
}

impl NsMutableArray {
    /// `Foundation.NSMutableArray.sort(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sort(using:)"))]
    pub fn sort(&self, sort_descriptors: &[&NsSortDescriptor]) {
        let _ = sort_descriptors;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.init(array:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:)"))]
    pub fn with_array(platform: Platform, an_array: &NsArray) -> NsMutableArray {
        let _ = an_array;
        platform.never()
    }
}

/// `Foundation.NSMutableAttributedString`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMutableAttributedString")
)]
pub struct NsMutableAttributedString {
    absent: Absent,
}

impl Clone for NsMutableAttributedString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableAttributedString {
    /// The value as a `Foundation.NSAttributedString`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableAttributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableAttributedString> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableAttributedString) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableAttributedString {
    /// `Foundation.NSMutableAttributedString.replaceCharacters(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceCharacters(in:with:)"))]
    pub fn replace_characters_in_with_str(&self, range: NsRange, str: &str) {
        let _ = (range, str);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.mutableString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mutableString"))]
    pub fn mutable_string(&self) -> NsMutableString {
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.replaceCharacters(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceCharacters(in:with:)"))]
    pub fn replace_characters_in_with_ns_attributed_string(
        &self,
        range: NsRange,
        attr_string: &NsAttributedString,
    ) {
        let _ = (range, attr_string);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.insert(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:at:)"))]
    pub fn insert(&self, attr_string: &NsAttributedString, loc: isize) {
        let _ = (attr_string, loc);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&self, attr_string: &NsAttributedString) {
        let _ = attr_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.deleteCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteCharacters(in:)"))]
    pub fn delete_characters(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.setAttributedString(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAttributedString(_:)"))]
    pub fn set_attributed_string(&self, attr_string: &NsAttributedString) {
        let _ = attr_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.beginEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginEditing()"))]
    pub fn begin_editing(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.endEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endEditing()"))]
    pub fn end_editing(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.init(contentsOf:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:baseURL:)", throws)
    )]
    pub fn with_contents_of_options_base_url(
        platform: Platform,
        url: &Url,
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsMutableAttributedString, Error> {
        let _ = (url, options, base_url);
        platform.never()
    }
}
