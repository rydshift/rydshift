// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `SanitizerConfig`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct SanitizerConfig {
    #[cfg_attr(rydshift, rydshift::web(member = "elements"))]
    pub elements: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::web(member = "removeElements"))]
    pub remove_elements: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::web(member = "replaceWithChildrenElements"))]
    pub replace_with_children_elements: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::web(member = "processingInstructions"))]
    pub processing_instructions: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::web(member = "removeProcessingInstructions"))]
    pub remove_processing_instructions: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::web(member = "attributes"))]
    pub attributes: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::web(member = "removeAttributes"))]
    pub remove_attributes: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::web(member = "comments"))]
    pub comments: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "dataAttributes"))]
    pub data_attributes: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "javascriptURLs"))]
    pub javascript_ur_ls: Option<bool>,
}

/// The enumeration `SanitizerPresets`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SanitizerPresets {
    #[cfg_attr(rydshift, rydshift::web(value = "default"))]
    Default,
}

/// The dictionary `SanitizerElementNamespaceWithAttributes`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct SanitizerElementNamespaceWithAttributes {
    #[cfg_attr(rydshift, rydshift::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift::web(member = "namespace"))]
    pub namespace: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::web(member = "attributes"))]
    pub attributes: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::web(member = "removeAttributes"))]
    pub remove_attributes: Option<Vec<JsValue>>,
}

/// The dictionary `SanitizerElementNamespace`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct SanitizerElementNamespace {
    #[cfg_attr(rydshift, rydshift::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift::web(member = "namespace"))]
    pub namespace: Option<Option<String>>,
}

/// The dictionary `SanitizerProcessingInstruction`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct SanitizerProcessingInstruction {
    #[cfg_attr(rydshift, rydshift::web(member = "target"))]
    pub target: String,
}

/// The dictionary `SanitizerAttributeNamespace`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct SanitizerAttributeNamespace {
    #[cfg_attr(rydshift, rydshift::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift::web(member = "namespace"))]
    pub namespace: Option<Option<String>>,
}

/// The enumeration `ImageDataPixelFormat`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImageDataPixelFormat {
    #[cfg_attr(rydshift, rydshift::web(value = "rgba-unorm8"))]
    RgbaUnorm8,
    #[cfg_attr(rydshift, rydshift::web(value = "rgba-float16"))]
    RgbaFloat16,
}

/// The enumeration `PredefinedColorSpace`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PredefinedColorSpace {
    #[cfg_attr(rydshift, rydshift::web(value = "srgb"))]
    Srgb,
    #[cfg_attr(rydshift, rydshift::web(value = "srgb-linear"))]
    SrgbLinear,
    #[cfg_attr(rydshift, rydshift::web(value = "display-p3"))]
    DisplayP3,
    #[cfg_attr(rydshift, rydshift::web(value = "display-p3-linear"))]
    DisplayP3Linear,
}

/// The dictionary `MessageEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MessageEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "data"))]
    pub data: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::web(member = "origin"))]
    pub origin: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "lastEventId"))]
    pub last_event_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "ports"))]
    pub ports: Option<Vec<MessagePort>>,
}

/// The dictionary `EventSourceInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct EventSourceInit {
    #[cfg_attr(rydshift, rydshift::web(member = "withCredentials"))]
    pub with_credentials: Option<bool>,
}

/// The dictionary `WorkerOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct WorkerOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "name"))]
    pub name: Option<String>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "type"))]
    pub type_: Option<WorkerType>,
    #[cfg_attr(rydshift, rydshift::web(member = "credentials"))]
    pub credentials: Option<RequestCredentials>,
}

/// The dictionary `SharedWorkerOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct SharedWorkerOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "name"))]
    pub name: Option<String>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "type"))]
    pub type_: Option<WorkerType>,
    #[cfg_attr(rydshift, rydshift::web(member = "credentials"))]
    pub credentials: Option<RequestCredentials>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "extendedLifetime"))]
    pub extended_lifetime: Option<bool>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "sameSiteCookies"))]
    pub same_site_cookies: Option<SameSiteCookiesType>,
}

/// The dictionary `WorkletOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct WorkletOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "credentials"))]
    pub credentials: Option<RequestCredentials>,
}

/// The dictionary `StorageEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct StorageEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "key"))]
    pub key: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::web(member = "oldValue"))]
    pub old_value: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::web(member = "newValue"))]
    pub new_value: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::web(member = "url"))]
    pub url: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "storageArea"))]
    pub storage_area: Option<Option<Storage>>,
}

/// The enumeration `CanvasColorType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CanvasColorType {
    #[cfg_attr(rydshift, rydshift::web(value = "unorm8"))]
    Unorm8,
    #[cfg_attr(rydshift, rydshift::web(value = "float16"))]
    Float16,
}
