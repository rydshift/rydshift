// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSDocumentController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDocumentController", main_actor)
)]
pub struct NsDocumentController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsDocumentController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsDocumentController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDocumentController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDocumentController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDocumentController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDocumentController {
    /// `AppKit.NSDocumentController.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> NsDocumentController {
        main.never()
    }

    /// `AppKit.NSDocumentController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsDocumentController {
        main.never()
    }

    /// `AppKit.NSDocumentController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsDocumentController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSDocumentController.documents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documents"))]
    pub fn documents(&self) -> Vec<NsDocument> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.currentDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentDocument"))]
    pub fn current_document(&self) -> Option<NsDocument> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.currentDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentDirectory"))]
    pub fn current_directory(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.document(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "document(for:)"))]
    pub fn document_for_url(&self, url: &Url) -> Option<NsDocument> {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.document(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "document(for:)"))]
    pub fn document_for_ns_window(&self, window: &NsWindow) -> Option<NsDocument> {
        let _ = window;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.addDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addDocument(_:)"))]
    pub fn add_document(&self, document: &NsDocument) {
        let _ = document;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.removeDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeDocument(_:)"))]
    pub fn remove_document(&self, document: &NsDocument) {
        let _ = document;
        match self.absent {}
    }
}

impl NsDocumentController {
    /// `AppKit.NSDocumentController.newDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "newDocument(_:)"))]
    pub fn new_document(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.openUntitledDocumentAndDisplay(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "openUntitledDocumentAndDisplay(_:)", throws)
    )]
    pub fn open_untitled_document_and_display(
        &self,
        display_document: bool,
    ) -> Result<NsDocument, Error> {
        let _ = display_document;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.makeUntitledDocument(ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeUntitledDocument(ofType:)", throws)
    )]
    pub fn make_untitled_document(&self, type_name: &str) -> Result<NsDocument, Error> {
        let _ = type_name;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.openDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "openDocument(_:)"))]
    pub fn open_document(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.urlsFromRunningOpenPanel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "urlsFromRunningOpenPanel()"))]
    pub fn urls_from_running_open_panel(&self) -> Option<Vec<Url>> {
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.runModalOpenPanel(_:forTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "runModalOpenPanel(_:forTypes:)")
    )]
    pub fn run_modal_open_panel(&self, open_panel: &NsOpenPanel, types: Option<&[&str]>) -> isize {
        let _ = (open_panel, types);
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.beginOpenPanel(completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginOpenPanel(completionHandler:)", callback = "main")
    )]
    pub fn begin_open_panel_completion_handler(
        &self,
        completion_handler: Box<dyn FnMut(Option<Vec<Url>>)>,
    ) {
        let _ = completion_handler;
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.beginOpenPanel(_:forTypes:completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "beginOpenPanel(_:forTypes:completionHandler:)",
            callback = "main"
        )
    )]
    pub fn begin_open_panel_for_types_completion_handler(
        &self,
        open_panel: &NsOpenPanel,
        in_types: Option<&[&str]>,
        completion_handler: Box<dyn FnMut(isize)>,
    ) {
        let _ = (open_panel, in_types, completion_handler);
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.makeDocument(withContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeDocument(withContentsOf:ofType:)", throws)
    )]
    pub fn make_document_with_contents_of_of_type(
        &self,
        url: &Url,
        type_name: &str,
    ) -> Result<NsDocument, Error> {
        let _ = (url, type_name);
        match self.absent {}
    }

    /// `AppKit.NSDocumentController.makeDocument(for:withContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeDocument(for:withContentsOf:ofType:)", throws)
    )]
    pub fn make_document_for_with_contents_of_of_type(
        &self,
        url_or_nil: Option<&Url>,
        contents_url: &Url,
        type_name: &str,
    ) -> Result<NsDocument, Error> {
        let _ = (url_or_nil, contents_url, type_name);
        match self.absent {}
    }
}
