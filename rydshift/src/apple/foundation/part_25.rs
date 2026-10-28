// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CurrencyFormatStyleConfigurationSignDisplayStrategy {
    /// `Foundation.CurrencyFormatStyleConfiguration.SignDisplayStrategy.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> CurrencyFormatStyleConfigurationSignDisplayStrategy {
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.SignDisplayStrategy.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> CurrencyFormatStyleConfigurationSignDisplayStrategy {
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.SignDisplayStrategy.always(showZero:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "always(showZero:)"))]
    pub fn always(
        platform: Platform,
        show_zero: bool,
    ) -> CurrencyFormatStyleConfigurationSignDisplayStrategy {
        let _ = show_zero;
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.SignDisplayStrategy.accounting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "accounting"))]
    pub fn accounting(platform: Platform) -> CurrencyFormatStyleConfigurationSignDisplayStrategy {
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.SignDisplayStrategy.accountingAlways(showZero:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "accountingAlways(showZero:)")
    )]
    pub fn accounting_always(
        platform: Platform,
        show_zero: bool,
    ) -> CurrencyFormatStyleConfigurationSignDisplayStrategy {
        let _ = show_zero;
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.SignDisplayStrategy.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Data`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Data"))]
pub struct Data {
    pub(crate) absent: Absent,
}

impl Clone for Data {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Data {
    /// `Foundation.Data.init(repeating:count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(repeating:count:)"))]
    pub fn with_repeating_count(platform: Platform, repeated_value: u8, count: isize) -> Data {
        let _ = (repeated_value, count);
        platform.never()
    }

    /// `Foundation.Data.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, capacity: isize) -> Data {
        let _ = capacity;
        platform.never()
    }

    /// `Foundation.Data.init(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(count:)"))]
    pub fn with_count(platform: Platform, count: isize) -> Data {
        let _ = count;
        platform.never()
    }

    /// `Foundation.Data.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Data {
        platform.never()
    }

    /// `Foundation.Data.init(contentsOf:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:)", throws)
    )]
    pub fn with_contents_of_options(
        platform: Platform,
        url: &Url,
        options: NsDataReadingOptions,
    ) -> Result<Data, Error> {
        let _ = (url, options);
        platform.never()
    }

    /// `Foundation.Data.reserveCapacity(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reserveCapacity(_:)"))]
    pub fn reserve_capacity(&mut self, minimum_capacity: isize) {
        let _ = minimum_capacity;
        match self.absent {}
    }

    /// `Foundation.Data.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.Data.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count", set))]
    pub fn set_count(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Data.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&mut self, other: &[u8]) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.Data.write(to:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:options:)", throws))]
    pub fn write(&self, url: &Url, options: NsDataWritingOptions) -> Result<(), Error> {
        let _ = (url, options);
        match self.absent {}
    }
}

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
