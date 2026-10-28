// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsData {
    /// `Foundation.NSData.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSData.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSData.regions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "regions"))]
    pub fn regions(&self) -> Vec<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.NSData.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, position: isize) -> u8 {
        let _ = position;
        match self.absent {}
    }

    /// `Foundation.NSData.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSData.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsData> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSData.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSData.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, other: &[u8]) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.NSData.subdata(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subdata(with:)"))]
    pub fn subdata(&self, range: NsRange) -> Vec<u8> {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSData.write(toFile:atomically:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(toFile:atomically:)"))]
    pub fn write_to_file_atomically(&self, path: &str, use_auxiliary_file: bool) -> bool {
        let _ = (path, use_auxiliary_file);
        match self.absent {}
    }
}

impl NsData {
    /// `Foundation.NSData.write(to:atomically:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:atomically:)"))]
    pub fn write_to_atomically(&self, url: &Url, atomically: bool) -> bool {
        let _ = (url, atomically);
        match self.absent {}
    }

    /// `Foundation.NSData.write(toFile:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "write(toFile:options:)", throws)
    )]
    pub fn write_to_file_options(
        &self,
        path: &str,
        write_options_mask: NsDataWritingOptions,
    ) -> Result<(), Error> {
        let _ = (path, write_options_mask);
        match self.absent {}
    }

    /// `Foundation.NSData.write(to:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:options:)", throws))]
    pub fn write_to_options(
        &self,
        url: &Url,
        write_options_mask: NsDataWritingOptions,
    ) -> Result<(), Error> {
        let _ = (url, write_options_mask);
        match self.absent {}
    }

    /// `Foundation.NSData.range(of:options:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "range(of:options:in:)"))]
    pub fn range(
        &self,
        data_to_find: &[u8],
        mask: NsDataSearchOptions,
        search_range: NsRange,
    ) -> NsRange {
        let _ = (data_to_find, mask, search_range);
        match self.absent {}
    }

    /// `Foundation.NSData.init(contentsOfFile:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOfFile:options:)", throws)
    )]
    pub fn with_contents_of_file_options(
        platform: Platform,
        path: &str,
        read_options_mask: NsDataReadingOptions,
    ) -> Result<NsData, Error> {
        let _ = (path, read_options_mask);
        platform.never()
    }

    /// `Foundation.NSData.init(contentsOf:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:)", throws)
    )]
    pub fn with_contents_of_options(
        platform: Platform,
        url: &Url,
        read_options_mask: NsDataReadingOptions,
    ) -> Result<NsData, Error> {
        let _ = (url, read_options_mask);
        platform.never()
    }

    /// `Foundation.NSData.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, path: &str) -> Option<NsData> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.NSData.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, url: &Url) -> Option<NsData> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSData.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> NsData {
        let _ = data;
        platform.never()
    }

    /// `Foundation.NSData.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options_str(
        platform: Platform,
        base_64_string: &str,
        options: NsDataBase64DecodingOptions,
    ) -> Option<NsData> {
        let _ = (base_64_string, options);
        platform.never()
    }
}

impl NsData {
    /// `Foundation.NSData.base64EncodedString(options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "base64EncodedString(options:)")
    )]
    pub fn base64_encoded_string(&self, options: NsDataBase64EncodingOptions) -> String {
        let _ = options;
        match self.absent {}
    }

    /// `Foundation.NSData.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options_u8(
        platform: Platform,
        base_64_data: &[u8],
        options: NsDataBase64DecodingOptions,
    ) -> Option<NsData> {
        let _ = (base_64_data, options);
        platform.never()
    }

    /// `Foundation.NSData.base64EncodedData(options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "base64EncodedData(options:)"))]
    pub fn base64_encoded_data(&self, options: NsDataBase64EncodingOptions) -> Vec<u8> {
        let _ = options;
        match self.absent {}
    }

    /// `Foundation.NSData.decompressed(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decompressed(using:)", throws)
    )]
    pub fn decompressed(&self, algorithm: NsDataCompressionAlgorithm) -> Result<NsData, Error> {
        let _ = algorithm;
        match self.absent {}
    }

    /// `Foundation.NSData.compressed(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compressed(using:)", throws))]
    pub fn compressed(&self, algorithm: NsDataCompressionAlgorithm) -> Result<NsData, Error> {
        let _ = algorithm;
        match self.absent {}
    }

    /// `Foundation.NSData.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsData {
        platform.never()
    }
}
