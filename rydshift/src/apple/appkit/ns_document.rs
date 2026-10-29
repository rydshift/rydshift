// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDocument", main_actor)
)]
pub struct NsDocument {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsDocument {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity"))]
    pub fn user_activity(&self) -> Option<NsUserActivity> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity", set))]
    pub fn set_user_activity(&self, value: Option<&NsUserActivity>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.updateUserActivityState(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateUserActivityState(_:)"))]
    pub fn update_user_activity_state(&self, activity: &NsUserActivity) {
        let _ = activity;
        match self.absent {}
    }

    /// `AppKit.NSDocument.restoreWindow(withIdentifier:state:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "restoreWindow(withIdentifier:state:)",
            throws,
            async,
            nonisolated
        )
    )]
    pub fn restore_window(
        &self,
        identifier: &NsUserInterfaceItemIdentifier,
        state: &NsCoder,
    ) -> Pending<Result<NsWindow, Error>> {
        let _ = (identifier, state);
        match self.absent {}
    }

    /// `AppKit.NSDocument.encodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeRestorableState(with:)")
    )]
    pub fn encode_restorable_state_with(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSDocument.encodeRestorableState(with:backgroundQueue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeRestorableState(with:backgroundQueue:)")
    )]
    pub fn encode_restorable_state_with_background_queue(
        &self,
        coder: &NsCoder,
        queue: &OperationQueue,
    ) {
        let _ = (coder, queue);
        match self.absent {}
    }

    /// `AppKit.NSDocument.restoreState(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "restoreState(with:)"))]
    pub fn restore_state(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSDocument.invalidateRestorableState()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateRestorableState()"))]
    pub fn invalidate_restorable_state(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDocument.restorableStateKeyPaths`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "restorableStateKeyPaths")
    )]
    pub fn restorable_state_key_paths(main: MainThread) -> Vec<String> {
        main.never()
    }

    /// `AppKit.NSDocument.lastComponentOfFileName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastComponentOfFileName"))]
    pub fn last_component_of_file_name(&self) -> String {
        match self.absent {}
    }
}

impl NsDocument {
    /// Sets `AppKit.NSDocument.lastComponentOfFileName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lastComponentOfFileName", set)
    )]
    pub fn set_last_component_of_file_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.objectSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "objectSpecifier"))]
    pub fn object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// `AppKit.NSDocument.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsDocument {
        main.never()
    }

    /// `AppKit.NSDocument.init(type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:)", throws))]
    pub fn with_type(main: MainThread, type_name: &str) -> Result<NsDocument, Error> {
        let _ = type_name;
        main.never()
    }

    /// `AppKit.NSDocument.canConcurrentlyReadDocuments(ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canConcurrentlyReadDocuments(ofType:)")
    )]
    pub fn can_concurrently_read_documents(main: MainThread, type_name: &str) -> bool {
        let _ = type_name;
        main.never()
    }

    /// `AppKit.NSDocument.init(contentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:ofType:)", throws)
    )]
    pub fn with_contents_of_of_type(
        main: MainThread,
        url: &Url,
        type_name: &str,
    ) -> Result<NsDocument, Error> {
        let _ = (url, type_name);
        main.never()
    }

    /// `AppKit.NSDocument.init(for:withContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(for:withContentsOf:ofType:)", throws)
    )]
    pub fn with_for_with_contents_of_of_type(
        main: MainThread,
        url_or_nil: Option<&Url>,
        contents_url: &Url,
        type_name: &str,
    ) -> Result<NsDocument, Error> {
        let _ = (url_or_nil, contents_url, type_name);
        main.never()
    }

    /// `AppKit.NSDocument.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType", nonisolated))]
    pub fn file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.fileType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "fileType", set, nonisolated)
    )]
    pub fn set_file_type(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL", nonisolated))]
    pub fn file_url(&self) -> Option<Url> {
        match self.absent {}
    }
}
