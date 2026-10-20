// What `datacue` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DataCue`: [MDN](https://developer.mozilla.org/docs/Web/API/DataCue).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.DataCue`).
#[cfg_attr(rydshift, rydshift::host(interface = "DataCue"))]
pub struct DataCue {
    pub(in crate::sys) parent: TextTrackCue,
}

impl std::ops::Deref for DataCue {
    type Target = TextTrackCue;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &TextTrackCue {
        &self.parent
    }
}

impl Clone for DataCue {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DataCue {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DataCue {}

impl Handle for DataCue {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DataCue {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "DataCue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DataCue {
    /// `new DataCue(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.DataCue.DataCue`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "DataCue"))]
    pub fn new(
        scope: &Window,
        feature: crate::features::DataCue,
        start_time: f64,
        end_time: f64,
        value: &JsValue,
    ) -> DataCue {
        let _ = (feature, start_time, end_time, value);
        match scope.absent {}
    }

    /// `new DataCue(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.DataCue.DataCue`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "DataCue"))]
    pub fn new_with_type(
        scope: &Window,
        feature: crate::features::DataCue,
        start_time: f64,
        end_time: f64,
        value: &JsValue,
        type_: &str,
    ) -> DataCue {
        let _ = (feature, start_time, end_time, value, type_);
        match scope.absent {}
    }

    /// `DataCue.value`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.DataCue.value`).
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> JsValue {
        match self.absent {}
    }

    /// `DataCue.value`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.DataCue.value`).
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: &JsValue) {
        let _ = value;
        match self.absent {}
    }

    /// `DataCue.type`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.DataCue.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }
}
