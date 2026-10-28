// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DataTransferItem`: [MDN](https://developer.mozilla.org/docs/Web/API/DataTransferItem).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DataTransferItem"))]
pub struct DataTransferItem {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DataTransferItem {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DataTransferItem {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DataTransferItem {}

impl Handle for DataTransferItem {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DataTransferItem {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DataTransferItem"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DataTransferItem {
    /// `DataTransferItem.kind`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kind"))]
    pub fn kind(&self) -> String {
        match self.absent {}
    }

    /// `DataTransferItem.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `DataTransferItem.getAsString`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAsString"))]
    pub fn get_as_string(&self, callback: Option<&JsFunction>) {
        let _ = callback;
        match self.absent {}
    }

    /// `DataTransferItem.getAsFile`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAsFile"))]
    pub fn get_as_file(&self) -> Option<File> {
        match self.absent {}
    }
}

/// `DragEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/DragEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DragEvent"))]
pub struct DragEvent {
    pub(in crate::web::sys) parent: MouseEvent,
}

impl std::ops::Deref for DragEvent {
    type Target = MouseEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &MouseEvent {
        &self.parent
    }
}

impl Clone for DragEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DragEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DragEvent {}

impl Handle for DragEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DragEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DragEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DragEvent {
    /// `new DragEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DragEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<DragEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new DragEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DragEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &DragEventInit,
    ) -> Result<DragEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `DragEvent.dataTransfer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dataTransfer"))]
    pub fn data_transfer(&self) -> Option<DataTransfer> {
        match self.absent {}
    }
}

/// `Origin`: [MDN](https://developer.mozilla.org/docs/Web/API/Origin).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Origin`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Origin"))]
pub struct Origin {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Origin {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Origin {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Origin {}

impl Handle for Origin {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Origin {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Origin"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
