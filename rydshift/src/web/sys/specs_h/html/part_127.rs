// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DataTransfer {
    /// `new DataTransfer(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DataTransfer"))]
    pub fn new(scope: &Window) -> DataTransfer {
        match scope.absent {}
    }

    /// `DataTransfer.dropEffect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dropEffect"))]
    pub fn drop_effect(&self) -> String {
        match self.absent {}
    }

    /// `DataTransfer.dropEffect`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "dropEffect"))]
    pub fn set_drop_effect(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `DataTransfer.effectAllowed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "effectAllowed"))]
    pub fn effect_allowed(&self) -> String {
        match self.absent {}
    }

    /// `DataTransfer.effectAllowed`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "effectAllowed"))]
    pub fn set_effect_allowed(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `DataTransfer.items`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "items"))]
    pub fn items(&self) -> DataTransferItemList {
        match self.absent {}
    }

    /// `DataTransfer.setDragImage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setDragImage"))]
    pub fn set_drag_image(&self, image: &Element, x: i32, y: i32) {
        let _ = (image, x, y);
        match self.absent {}
    }

    /// `DataTransfer.types`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "types"))]
    pub fn types(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `DataTransfer.getData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getData"))]
    pub fn get_data(&self, format: &str) -> String {
        let _ = format;
        match self.absent {}
    }

    /// `DataTransfer.setData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setData"))]
    pub fn set_data(&self, format: &str, data: &str) {
        let _ = (format, data);
        match self.absent {}
    }
}

impl DataTransfer {
    /// `DataTransfer.clearData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearData"))]
    pub fn clear_data(&self) {
        match self.absent {}
    }

    /// `DataTransfer.clearData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearData"))]
    pub fn clear_data_with_format(&self, format: &str) {
        let _ = format;
        match self.absent {}
    }

    /// `DataTransfer.files`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "files"))]
    pub fn files(&self) -> FileList {
        match self.absent {}
    }
}

/// `DataTransferItemList`: [MDN](https://developer.mozilla.org/docs/Web/API/DataTransferItemList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DataTransferItemList"))]
pub struct DataTransferItemList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DataTransferItemList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DataTransferItemList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DataTransferItemList {}

impl Handle for DataTransferItemList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DataTransferItemList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DataTransferItemList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DataTransferItemList {
    /// `DataTransferItemList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `DataTransferItemList.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws))]
    pub fn add_with_str_and_str(
        &self,
        data: &str,
        type_: &str,
    ) -> Result<Option<DataTransferItem>, NotSupportedError> {
        let _ = (data, type_);
        match self.absent {}
    }

    /// `DataTransferItemList.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws))]
    pub fn add_with_file(
        &self,
        data: &File,
    ) -> Result<Option<DataTransferItem>, NotSupportedError> {
        let _ = data;
        match self.absent {}
    }

    /// `DataTransferItemList.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "remove", throws))]
    pub fn remove(&self, index: u32) -> Result<(), InvalidStateError> {
        let _ = index;
        match self.absent {}
    }

    /// `DataTransferItemList.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear", throws))]
    pub fn clear(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}
