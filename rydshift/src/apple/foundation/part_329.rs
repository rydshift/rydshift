// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSession {
    /// `Foundation.URLSession.dataTaskPublisher(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataTaskPublisher(for:)"))]
    pub fn data_task_publisher_for_url(&self, url: &Url) -> UrlSessionDataTaskPublisher {
        let _ = url;
        match self.absent {}
    }

    /// `Foundation.URLSession.dataTaskPublisher(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataTaskPublisher(for:)"))]
    pub fn data_task_publisher_for_url_request(
        &self,
        request: &UrlRequest,
    ) -> UrlSessionDataTaskPublisher {
        let _ = request;
        match self.absent {}
    }

    /// `Foundation.URLSession.data(for:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "data(for:delegate:)", throws, async)
    )]
    pub fn data_for_delegate(
        &self,
        request: &UrlRequest,
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(Vec<u8>, UrlResponse), Error>> {
        let _ = (request, delegate);
        match self.absent {}
    }

    /// `Foundation.URLSession.data(from:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "data(from:delegate:)", throws, async)
    )]
    pub fn data_from_delegate(
        &self,
        url: &Url,
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(Vec<u8>, UrlResponse), Error>> {
        let _ = (url, delegate);
        match self.absent {}
    }

    /// `Foundation.URLSession.upload(for:fromFile:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "upload(for:fromFile:delegate:)", throws, async)
    )]
    pub fn upload_for_from_file_delegate(
        &self,
        request: &UrlRequest,
        file_url: &Url,
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(Vec<u8>, UrlResponse), Error>> {
        let _ = (request, file_url, delegate);
        match self.absent {}
    }

    /// `Foundation.URLSession.upload(for:from:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "upload(for:from:delegate:)", throws, async)
    )]
    pub fn upload_for_from_delegate(
        &self,
        request: &UrlRequest,
        body_data: &[u8],
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(Vec<u8>, UrlResponse), Error>> {
        let _ = (request, body_data, delegate);
        match self.absent {}
    }

    /// `Foundation.URLSession.download(for:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "download(for:delegate:)", throws, async)
    )]
    pub fn download_for_delegate(
        &self,
        request: &UrlRequest,
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(Url, UrlResponse), Error>> {
        let _ = (request, delegate);
        match self.absent {}
    }

    /// `Foundation.URLSession.download(from:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "download(from:delegate:)", throws, async)
    )]
    pub fn download_from_delegate(
        &self,
        url: &Url,
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(Url, UrlResponse), Error>> {
        let _ = (url, delegate);
        match self.absent {}
    }

    /// `Foundation.URLSession.download(resumeFrom:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "download(resumeFrom:delegate:)", throws, async)
    )]
    pub fn download_resume_from_delegate(
        &self,
        resume_data: &[u8],
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(Url, UrlResponse), Error>> {
        let _ = (resume_data, delegate);
        match self.absent {}
    }

    /// `Foundation.URLSession.bytes(for:delegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "bytes(for:delegate:)", throws, async)
    )]
    pub fn bytes_for_delegate(
        &self,
        request: &UrlRequest,
        delegate: Option<&AnyUrlSessionTaskDelegate>,
    ) -> Pending<Result<(UrlSessionAsyncBytes, UrlResponse), Error>> {
        let _ = (request, delegate);
        match self.absent {}
    }
}
