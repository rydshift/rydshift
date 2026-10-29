// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFastEnumerationIterator {
    /// `Foundation.NSFastEnumerationIterator.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, enumerable: &AnyNsFastEnumeration) -> NsFastEnumerationIterator {
        let _ = enumerable;
        platform.never()
    }
}

/// `Foundation.NSFastEnumerationState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSFastEnumerationState")
)]
pub struct NsFastEnumerationState {
    pub(crate) absent: Absent,
}

impl Clone for NsFastEnumerationState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFastEnumerationState {
    /// `Foundation.NSFastEnumerationState.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFastEnumerationState {
        platform.never()
    }
}

/// `Foundation.NSFileAccessIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSFileAccessIntent")
)]
pub struct NsFileAccessIntent {
    pub(crate) absent: Absent,
}

impl Clone for NsFileAccessIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFileAccessIntent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSFileAccessIntent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFileAccessIntent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFileAccessIntent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
