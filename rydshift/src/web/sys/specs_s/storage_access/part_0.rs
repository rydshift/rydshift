// What `storage-access` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.hasStorageAccess`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "hasStorageAccess", throws, promise)
    )]
    pub fn has_storage_access(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `Document.requestStorageAccess`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestStorageAccess", throws, promise)
    )]
    pub fn request_storage_access(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}
