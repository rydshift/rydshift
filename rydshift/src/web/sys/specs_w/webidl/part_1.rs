// What `webidl` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomException {
    /// `DOMException.INDEX_SIZE_ERR`.
    pub const INDEX_SIZE_ERR: u16 = 1;

    /// `DOMException.DOMSTRING_SIZE_ERR`.
    pub const DOMSTRING_SIZE_ERR: u16 = 2;

    /// `DOMException.HIERARCHY_REQUEST_ERR`.
    pub const HIERARCHY_REQUEST_ERR: u16 = 3;

    /// `DOMException.WRONG_DOCUMENT_ERR`.
    pub const WRONG_DOCUMENT_ERR: u16 = 4;

    /// `DOMException.INVALID_CHARACTER_ERR`.
    pub const INVALID_CHARACTER_ERR: u16 = 5;

    /// `DOMException.NO_DATA_ALLOWED_ERR`.
    pub const NO_DATA_ALLOWED_ERR: u16 = 6;

    /// `DOMException.NO_MODIFICATION_ALLOWED_ERR`.
    pub const NO_MODIFICATION_ALLOWED_ERR: u16 = 7;

    /// `DOMException.NOT_FOUND_ERR`.
    pub const NOT_FOUND_ERR: u16 = 8;

    /// `DOMException.NOT_SUPPORTED_ERR`.
    pub const NOT_SUPPORTED_ERR: u16 = 9;

    /// `DOMException.INUSE_ATTRIBUTE_ERR`.
    pub const INUSE_ATTRIBUTE_ERR: u16 = 10;

    /// `DOMException.INVALID_STATE_ERR`.
    pub const INVALID_STATE_ERR: u16 = 11;

    /// `DOMException.SYNTAX_ERR`.
    pub const SYNTAX_ERR: u16 = 12;

    /// `DOMException.INVALID_MODIFICATION_ERR`.
    pub const INVALID_MODIFICATION_ERR: u16 = 13;

    /// `DOMException.NAMESPACE_ERR`.
    pub const NAMESPACE_ERR: u16 = 14;

    /// `DOMException.INVALID_ACCESS_ERR`.
    pub const INVALID_ACCESS_ERR: u16 = 15;

    /// `DOMException.VALIDATION_ERR`.
    pub const VALIDATION_ERR: u16 = 16;

    /// `DOMException.TYPE_MISMATCH_ERR`.
    pub const TYPE_MISMATCH_ERR: u16 = 17;

    /// `DOMException.SECURITY_ERR`.
    pub const SECURITY_ERR: u16 = 18;

    /// `DOMException.NETWORK_ERR`.
    pub const NETWORK_ERR: u16 = 19;

    /// `DOMException.ABORT_ERR`.
    pub const ABORT_ERR: u16 = 20;

    /// `DOMException.URL_MISMATCH_ERR`.
    pub const URL_MISMATCH_ERR: u16 = 21;

    /// `DOMException.QUOTA_EXCEEDED_ERR`.
    pub const QUOTA_EXCEEDED_ERR: u16 = 22;

    /// `DOMException.TIMEOUT_ERR`.
    pub const TIMEOUT_ERR: u16 = 23;

    /// `DOMException.INVALID_NODE_TYPE_ERR`.
    pub const INVALID_NODE_TYPE_ERR: u16 = 24;

    /// `DOMException.DATA_CLONE_ERR`.
    pub const DATA_CLONE_ERR: u16 = 25;
}

/// The dictionary `QuotaExceededErrorOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct QuotaExceededErrorOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "quota"))]
    pub quota: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requested"))]
    pub requested: Option<f64>,
}
