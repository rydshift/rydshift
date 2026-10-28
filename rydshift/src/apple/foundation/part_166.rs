// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableArray {
    /// `Foundation.NSMutableArray.setArray(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setArray(_:)"))]
    pub fn set_array(&self, other_array: &[&NsObject]) {
        let _ = other_array;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.insert(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:at:)"))]
    pub fn insert_at_ns_object_index_set(&self, objects: &[&NsObject], indexes: &IndexSet) {
        let _ = (objects, indexes);
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObjects(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObjects(at:)"))]
    pub fn remove_objects_at(&self, indexes: &IndexSet) {
        let _ = indexes;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.replaceObjects(at:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceObjects(at:with:)"))]
    pub fn replace_objects_at_with(&self, indexes: &IndexSet, objects: &[&NsObject]) {
        let _ = (indexes, objects);
        match self.absent {}
    }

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

    /// `Foundation.NSMutableArray.init(object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:)"))]
    pub fn with_object(platform: Platform, an_object: &NsObject) -> NsMutableArray {
        let _ = an_object;
        platform.never()
    }

    /// `Foundation.NSMutableArray.init(array:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:copyItems:)"))]
    pub fn with_array_copy_items(
        platform: Platform,
        array: &[&NsObject],
        flag: bool,
    ) -> NsMutableArray {
        let _ = (array, flag);
        platform.never()
    }
}

/// `Foundation.NSMutableAttributedString`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMutableAttributedString")
)]
pub struct NsMutableAttributedString {
    pub(crate) absent: Absent,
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

    /// `Foundation.NSMutableAttributedString.addAttribute(_:value:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addAttribute(_:value:range:)")
    )]
    pub fn add_attribute(&self, name: &NsAttributedStringKey, value: &NsObject, range: NsRange) {
        let _ = (name, value, range);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.removeAttribute(_:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAttribute(_:range:)"))]
    pub fn remove_attribute(&self, name: &NsAttributedStringKey, range: NsRange) {
        let _ = (name, range);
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
}
