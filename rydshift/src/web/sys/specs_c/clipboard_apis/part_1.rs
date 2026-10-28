// What `clipboard-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ClipboardItem {
    /// `ClipboardItem.presentationStyle`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.presentationStyle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "presentationStyle"))]
    pub fn presentation_style(
        &self,
        feature: crate::web::sys::features::ClipboardItemPresentationStyle,
    ) -> PresentationStyle {
        let _ = feature;
        match self.absent {}
    }

    /// `ClipboardItem.types`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.types`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "types"))]
    pub fn types(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `ClipboardItem.getType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.getType`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getType", throws, promise))]
    pub fn get_type(&self, type_: &str) -> Promised<Result<Blob, JsError>> {
        let _ = type_;
        match self.absent {}
    }

    /// `ClipboardItem.supports`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.supports_static`).
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "ClipboardItem.supports"))]
    pub fn supports(
        scope: &Window,
        feature: crate::web::sys::features::ClipboardItemSupports,
        type_: &str,
    ) -> bool {
        let _ = (feature, type_);
        match scope.absent {}
    }
}

/// `Clipboard`: [MDN](https://developer.mozilla.org/docs/Web/API/Clipboard).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Clipboard"))]
pub struct Clipboard {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Clipboard {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Clipboard {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Clipboard {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Clipboard {}

impl Handle for Clipboard {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Clipboard {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Clipboard"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Clipboard {
    /// `Clipboard.read`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.read`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "read", throws, promise))]
    pub fn read(
        &self,
        feature: crate::web::sys::features::ClipboardRead,
    ) -> Promised<Result<Vec<ClipboardItem>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Clipboard.read`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.read`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "read", throws, promise))]
    pub fn read_with_formats(
        &self,
        feature: crate::web::sys::features::ClipboardRead,
        formats: &ClipboardUnsanitizedFormats,
    ) -> Promised<Result<Vec<ClipboardItem>, JsError>> {
        let _ = (feature, formats);
        match self.absent {}
    }

    /// `Clipboard.readText`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.readText`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "readText", throws, promise))]
    pub fn read_text(
        &self,
        feature: crate::web::sys::features::ClipboardReadText,
    ) -> Promised<Result<String, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Clipboard.write`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.write`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "write", throws, promise))]
    pub fn write(
        &self,
        feature: crate::web::sys::features::ClipboardWrite,
        data: &[ClipboardItem],
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, data);
        match self.absent {}
    }

    /// `Clipboard.writeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "writeText", throws, promise))]
    pub fn write_text(&self, data: &str) -> Promised<Result<(), JsError>> {
        let _ = data;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.clipboard`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clipboard"))]
    pub fn clipboard(&self) -> Clipboard {
        match self.absent {}
    }
}

/// The dictionary `ClipboardEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ClipboardEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clipboardData"))]
    pub clipboard_data: Option<Option<DataTransfer>>,
}

/// The dictionary `ClipboardChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ClipboardChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "types"))]
    pub types: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "changeId"))]
    pub change_id: Option<JsValue>,
}
