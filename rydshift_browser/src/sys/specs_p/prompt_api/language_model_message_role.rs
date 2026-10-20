// What `prompt-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `LanguageModelMessageRole`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LanguageModelMessageRole {
    #[cfg_attr(rydshift, rydshift::host(value = "system"))]
    System,
    #[cfg_attr(rydshift, rydshift::host(value = "user"))]
    User,
    #[cfg_attr(rydshift, rydshift::host(value = "assistant"))]
    Assistant,
}

/// The dictionary `LanguageModelMessageContent`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct LanguageModelMessageContent {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: LanguageModelMessageType,
    #[cfg_attr(rydshift, rydshift::host(member = "value"))]
    pub value: LanguageModelMessageValue,
}

/// The enumeration `LanguageModelMessageType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LanguageModelMessageType {
    #[cfg_attr(rydshift, rydshift::host(value = "text"))]
    Text,
    #[cfg_attr(rydshift, rydshift::host(value = "image"))]
    Image,
    #[cfg_attr(rydshift, rydshift::host(value = "audio"))]
    Audio,
    #[cfg_attr(rydshift, rydshift::host(value = "tool-call"))]
    ToolCall,
    #[cfg_attr(rydshift, rydshift::host(value = "tool-response"))]
    ToolResponse,
}
