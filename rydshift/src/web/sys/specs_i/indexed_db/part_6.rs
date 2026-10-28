// What `IndexedDB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl IdbIndex {
    /// `IDBIndex.openCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openCursor", throws))]
    pub fn open_cursor_with_query_and_direction(
        &self,
        query: &JsValue,
        direction: IdbCursorDirection,
    ) -> Result<IdbRequest, IdbIndexOpenCursorError> {
        let _ = (query, direction);
        match self.absent {}
    }

    /// `IDBIndex.openKeyCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openKeyCursor", throws))]
    pub fn open_key_cursor(&self) -> Result<IdbRequest, IdbIndexOpenKeyCursorError> {
        match self.absent {}
    }

    /// `IDBIndex.openKeyCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openKeyCursor", throws))]
    pub fn open_key_cursor_with_query(
        &self,
        query: &JsValue,
    ) -> Result<IdbRequest, IdbIndexOpenKeyCursorError> {
        let _ = query;
        match self.absent {}
    }

    /// `IDBIndex.openKeyCursor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openKeyCursor", throws))]
    pub fn open_key_cursor_with_query_and_direction(
        &self,
        query: &JsValue,
        direction: IdbCursorDirection,
    ) -> Result<IdbRequest, IdbIndexOpenKeyCursorError> {
        let _ = (query, direction);
        match self.absent {}
    }
}

/// `IDBKeyRange`: [MDN](https://developer.mozilla.org/docs/Web/API/IDBKeyRange).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IDBKeyRange"))]
pub struct IdbKeyRange {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IdbKeyRange {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdbKeyRange {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdbKeyRange {}

impl Handle for IdbKeyRange {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdbKeyRange {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IDBKeyRange"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdbKeyRange {
    /// `IDBKeyRange.lower`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lower", throws))]
    pub fn lower(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `IDBKeyRange.upper`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "upper", throws))]
    pub fn upper(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `IDBKeyRange.lowerOpen`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lowerOpen"))]
    pub fn lower_open(&self) -> bool {
        match self.absent {}
    }

    /// `IDBKeyRange.upperOpen`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "upperOpen"))]
    pub fn upper_open(&self) -> bool {
        match self.absent {}
    }

    /// `IDBKeyRange.only`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IDBKeyRange.only", throws)
    )]
    pub fn only(scope: &Global, value: &JsValue) -> Result<IdbKeyRange, DataError> {
        let _ = value;
        match scope.absent {}
    }

    /// `IDBKeyRange.lowerBound`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IDBKeyRange.lowerBound", throws)
    )]
    pub fn lower_bound(scope: &Global, lower: &JsValue) -> Result<IdbKeyRange, DataError> {
        let _ = lower;
        match scope.absent {}
    }

    /// `IDBKeyRange.lowerBound`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IDBKeyRange.lowerBound", throws)
    )]
    pub fn lower_bound_with_open(
        scope: &Global,
        lower: &JsValue,
        open: bool,
    ) -> Result<IdbKeyRange, DataError> {
        let _ = (lower, open);
        match scope.absent {}
    }

    /// `IDBKeyRange.upperBound`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IDBKeyRange.upperBound", throws)
    )]
    pub fn upper_bound(scope: &Global, upper: &JsValue) -> Result<IdbKeyRange, DataError> {
        let _ = upper;
        match scope.absent {}
    }

    /// `IDBKeyRange.upperBound`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IDBKeyRange.upperBound", throws)
    )]
    pub fn upper_bound_with_open(
        scope: &Global,
        upper: &JsValue,
        open: bool,
    ) -> Result<IdbKeyRange, DataError> {
        let _ = (upper, open);
        match scope.absent {}
    }

    /// `IDBKeyRange.bound`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IDBKeyRange.bound", throws)
    )]
    pub fn bound(
        scope: &Global,
        lower: &JsValue,
        upper: &JsValue,
    ) -> Result<IdbKeyRange, DataError> {
        let _ = (lower, upper);
        match scope.absent {}
    }
}

impl IdbKeyRange {
    /// `IDBKeyRange.bound`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IDBKeyRange.bound", throws)
    )]
    pub fn bound_with_lower_open(
        scope: &Global,
        lower: &JsValue,
        upper: &JsValue,
        lower_open: bool,
    ) -> Result<IdbKeyRange, DataError> {
        let _ = (lower, upper, lower_open);
        match scope.absent {}
    }

    /// `IDBKeyRange.bound`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IDBKeyRange.bound", throws)
    )]
    pub fn bound_with_lower_open_and_upper_open(
        scope: &Global,
        lower: &JsValue,
        upper: &JsValue,
        lower_open: bool,
        upper_open: bool,
    ) -> Result<IdbKeyRange, DataError> {
        let _ = (lower, upper, lower_open, upper_open);
        match scope.absent {}
    }

    /// `IDBKeyRange.includes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "includes", throws))]
    pub fn includes(&self, key: &JsValue) -> Result<bool, DataError> {
        let _ = key;
        match self.absent {}
    }
}
