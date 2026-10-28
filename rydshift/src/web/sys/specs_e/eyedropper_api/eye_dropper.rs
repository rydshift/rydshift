// What `eyedropper-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EyeDropper`: [MDN](https://developer.mozilla.org/docs/Web/API/EyeDropper).
/// Shipped by Blink, not by every engine (browser-compat-data `api.EyeDropper`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EyeDropper"))]
pub struct EyeDropper {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for EyeDropper {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EyeDropper {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EyeDropper {}

impl Handle for EyeDropper {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EyeDropper {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "EyeDropper"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl EyeDropper {
    /// `new EyeDropper(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EyeDropper.EyeDropper`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "EyeDropper"))]
    pub fn new(scope: &Window, feature: crate::web::sys::features::EyeDropper) -> EyeDropper {
        let _ = feature;
        match scope.absent {}
    }

    /// `EyeDropper.open`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EyeDropper.open`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
    pub fn open(&self) -> Promised<Result<ColorSelectionResult, JsError>> {
        match self.absent {}
    }

    /// `EyeDropper.open`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.EyeDropper.open`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
    pub fn open_with_options(
        &self,
        options: &ColorSelectionOptions,
    ) -> Promised<Result<ColorSelectionResult, JsError>> {
        let _ = options;
        match self.absent {}
    }
}

/// The dictionary `ColorSelectionResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ColorSelectionResult {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sRGBHex"))]
    pub s_rgb_hex: Option<String>,
}

/// The dictionary `ColorSelectionOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ColorSelectionOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}
