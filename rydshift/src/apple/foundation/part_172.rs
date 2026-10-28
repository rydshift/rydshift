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

    /// `Foundation.NSMutableArray.add(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(_:)"))]
    pub fn add_(&self, an_object: &NsObject) {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.insert(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:at:)"))]
    pub fn insert_at_ns_object_isize(&self, an_object: &NsObject, index: isize) {
        let _ = (an_object, index);
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeLastObject()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLastObject()"))]
    pub fn remove_last_object(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObject(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(at:)"))]
    pub fn remove_object_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.replaceObject(at:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceObject(at:with:)"))]
    pub fn replace_object(&self, index: isize, an_object: &NsObject) {
        let _ = (index, an_object);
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

    /// `Foundation.NSMutableArray.addObjects(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addObjects(from:)"))]
    pub fn add_objects(&self, other_array: &[&NsObject]) {
        let _ = other_array;
        match self.absent {}
    }
}

impl NsMutableArray {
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

    /// `Foundation.NSMutableArray.remove(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:in:)"))]
    pub fn remove_in(&self, an_object: &NsObject, range: NsRange) {
        let _ = (an_object, range);
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&self, an_object: &NsObject) {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObject(identicalTo:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObject(identicalTo:in:)")
    )]
    pub fn remove_object_identical_to_in(&self, an_object: &NsObject, range: NsRange) {
        let _ = (an_object, range);
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObject(identicalTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(identicalTo:)"))]
    pub fn remove_object_identical_to(&self, an_object: &NsObject) {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObjects(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObjects(in:)"))]
    pub fn remove_objects_in_ns_object(&self, other_array: &[&NsObject]) {
        let _ = other_array;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.removeObjects(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObjects(in:)"))]
    pub fn remove_objects_in_ns_range(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.replaceObjects(in:withObjectsFrom:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceObjects(in:withObjectsFrom:range:)")
    )]
    pub fn replace_objects_in_with_objects_from_range(
        &self,
        range: NsRange,
        other_array: &[&NsObject],
        other_range: NsRange,
    ) {
        let _ = (range, other_array, other_range);
        match self.absent {}
    }

    /// `Foundation.NSMutableArray.replaceObjects(in:withObjectsFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceObjects(in:withObjectsFrom:)")
    )]
    pub fn replace_objects_in_with_objects_from(&self, range: NsRange, other_array: &[&NsObject]) {
        let _ = (range, other_array);
        match self.absent {}
    }
}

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
