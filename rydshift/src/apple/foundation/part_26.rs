// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Data {
    /// `Foundation.Data.advanced(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advanced(by:)"))]
    pub fn advanced(&self, amount: isize) -> Vec<u8> {
        let _ = amount;
        match self.absent {}
    }

    /// `Foundation.Data.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> u8 {
        let _ = index;
        match self.absent {}
    }

    /// Sets `Foundation.Data.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)", set))]
    pub fn set(&mut self, index: isize, value: u8) {
        let _ = (index, value);
        match self.absent {}
    }

    /// `Foundation.Data.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Data.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Data.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.Data.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.Data.makeIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeIterator()"))]
    pub fn make_iterator(&self) -> DataIterator {
        match self.absent {}
    }

    /// `Foundation.Data.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Data.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl Data {
    /// `Foundation.Data.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Data.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options_str(
        platform: Platform,
        base_64_string: &str,
        options: NsDataBase64DecodingOptions,
    ) -> Option<Data> {
        let _ = (base_64_string, options);
        platform.never()
    }

    /// `Foundation.Data.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options_u8(
        platform: Platform,
        base_64_data: &[u8],
        options: NsDataBase64DecodingOptions,
    ) -> Option<Data> {
        let _ = (base_64_data, options);
        platform.never()
    }

    /// `Foundation.Data.base64EncodedString(options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "base64EncodedString(options:)")
    )]
    pub fn base64_encoded_string(&self, options: NsDataBase64EncodingOptions) -> String {
        let _ = options;
        match self.absent {}
    }

    /// `Foundation.Data.base64EncodedData(options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "base64EncodedData(options:)"))]
    pub fn base64_encoded_data(&self, options: NsDataBase64EncodingOptions) -> Vec<u8> {
        let _ = options;
        match self.absent {}
    }

    /// `Foundation.Data.init(referencing:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(referencing:)"))]
    pub fn with_referencing(platform: Platform, reference: &NsData) -> Data {
        let _ = reference;
        platform.never()
    }
}

/// `Foundation.Data.Iterator`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Data.Iterator"))]
pub struct DataIterator {
    pub(crate) absent: Absent,
}

impl Clone for DataIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DataIterator {
    /// `Foundation.Data.Iterator.next()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "next()"))]
    pub fn next_(&mut self) -> Option<u8> {
        match self.absent {}
    }
}

/// `Foundation.Date`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Date"))]
pub struct Date {
    pub(crate) absent: Absent,
}

impl Clone for Date {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
