// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFileAccessIntent {
    /// `Foundation.NSFileAccessIntent.readingIntent(with:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readingIntent(with:options:)")
    )]
    pub fn reading_intent(
        platform: Platform,
        url: &Url,
        options: NsFileCoordinatorReadingOptions,
    ) -> NsFileAccessIntent {
        let _ = (url, options);
        platform.never()
    }

    /// `Foundation.NSFileAccessIntent.writingIntent(with:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "writingIntent(with:options:)")
    )]
    pub fn writing_intent(
        platform: Platform,
        url: &Url,
        options: NsFileCoordinatorWritingOptions,
    ) -> NsFileAccessIntent {
        let _ = (url, options);
        platform.never()
    }

    /// `Foundation.NSFileAccessIntent.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Url {
        match self.absent {}
    }

    /// `Foundation.NSFileAccessIntent.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFileAccessIntent {
        platform.never()
    }
}

/// `Foundation.NSFileCoordinator`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSFileCoordinator"))]
pub struct NsFileCoordinator {
    pub(crate) absent: Absent,
}

impl Clone for NsFileCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFileCoordinator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSFileCoordinator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFileCoordinator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFileCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFileCoordinator {
    /// `Foundation.NSFileCoordinator.addFilePresenter(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "addFilePresenter(_:)"))]
    pub fn add_file_presenter(platform: Platform, file_presenter: &AnyNsFilePresenter) {
        let _ = file_presenter;
        platform.never()
    }

    /// `Foundation.NSFileCoordinator.removeFilePresenter(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "removeFilePresenter(_:)")
    )]
    pub fn remove_file_presenter(platform: Platform, file_presenter: &AnyNsFilePresenter) {
        let _ = file_presenter;
        platform.never()
    }

    /// `Foundation.NSFileCoordinator.filePresenters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "filePresenters"))]
    pub fn file_presenters(platform: Platform) -> Vec<AnyNsFilePresenter> {
        platform.never()
    }

    /// `Foundation.NSFileCoordinator.init(filePresenter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(filePresenter:)"))]
    pub fn with_file_presenter(
        platform: Platform,
        file_presenter_or_nil: Option<&AnyNsFilePresenter>,
    ) -> NsFileCoordinator {
        let _ = file_presenter_or_nil;
        platform.never()
    }

    /// `Foundation.NSFileCoordinator.purposeIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "purposeIdentifier"))]
    pub fn purpose_identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NSFileCoordinator.purposeIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "purposeIdentifier", set))]
    pub fn set_purpose_identifier(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSFileCoordinator.item(at:willMoveTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:willMoveTo:)"))]
    pub fn item_at_will_move_to(&self, old_url: &Url, new_url: &Url) {
        let _ = (old_url, new_url);
        match self.absent {}
    }

    /// `Foundation.NSFileCoordinator.item(at:didMoveTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:didMoveTo:)"))]
    pub fn item_at_did_move_to(&self, old_url: &Url, new_url: &Url) {
        let _ = (old_url, new_url);
        match self.absent {}
    }

    /// `Foundation.NSFileCoordinator.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Foundation.NSFileCoordinator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFileCoordinator {
        platform.never()
    }
}

/// `Foundation.NSFileCoordinator.ReadingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSFileCoordinator.ReadingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFileCoordinatorReadingOptions(pub usize);

impl std::ops::BitOr for NsFileCoordinatorReadingOptions {
    type Output = NsFileCoordinatorReadingOptions;

    fn bitor(self, other: NsFileCoordinatorReadingOptions) -> NsFileCoordinatorReadingOptions {
        NsFileCoordinatorReadingOptions(self.0 | other.0)
    }
}

impl NsFileCoordinatorReadingOptions {
    /// `Foundation.NSFileCoordinator.ReadingOptions.withoutChanges`.
    pub const WITHOUT_CHANGES: NsFileCoordinatorReadingOptions = NsFileCoordinatorReadingOptions(1);

    /// `Foundation.NSFileCoordinator.ReadingOptions.resolvesSymbolicLink`.
    pub const RESOLVES_SYMBOLIC_LINK: NsFileCoordinatorReadingOptions =
        NsFileCoordinatorReadingOptions(2);

    /// `Foundation.NSFileCoordinator.ReadingOptions.immediatelyAvailableMetadataOnly`.
    pub const IMMEDIATELY_AVAILABLE_METADATA_ONLY: NsFileCoordinatorReadingOptions =
        NsFileCoordinatorReadingOptions(4);

    /// `Foundation.NSFileCoordinator.ReadingOptions.forUploading`.
    pub const FOR_UPLOADING: NsFileCoordinatorReadingOptions = NsFileCoordinatorReadingOptions(8);
}

/// `Foundation.NSFileCoordinator.WritingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSFileCoordinator.WritingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFileCoordinatorWritingOptions(pub usize);

impl std::ops::BitOr for NsFileCoordinatorWritingOptions {
    type Output = NsFileCoordinatorWritingOptions;

    fn bitor(self, other: NsFileCoordinatorWritingOptions) -> NsFileCoordinatorWritingOptions {
        NsFileCoordinatorWritingOptions(self.0 | other.0)
    }
}

impl NsFileCoordinatorWritingOptions {
    /// `Foundation.NSFileCoordinator.WritingOptions.forDeleting`.
    pub const FOR_DELETING: NsFileCoordinatorWritingOptions = NsFileCoordinatorWritingOptions(1);

    /// `Foundation.NSFileCoordinator.WritingOptions.forMoving`.
    pub const FOR_MOVING: NsFileCoordinatorWritingOptions = NsFileCoordinatorWritingOptions(2);

    /// `Foundation.NSFileCoordinator.WritingOptions.forMerging`.
    pub const FOR_MERGING: NsFileCoordinatorWritingOptions = NsFileCoordinatorWritingOptions(4);

    /// `Foundation.NSFileCoordinator.WritingOptions.forReplacing`.
    pub const FOR_REPLACING: NsFileCoordinatorWritingOptions = NsFileCoordinatorWritingOptions(8);

    /// `Foundation.NSFileCoordinator.WritingOptions.contentIndependentMetadataOnly`.
    pub const CONTENT_INDEPENDENT_METADATA_ONLY: NsFileCoordinatorWritingOptions =
        NsFileCoordinatorWritingOptions(16);
}
