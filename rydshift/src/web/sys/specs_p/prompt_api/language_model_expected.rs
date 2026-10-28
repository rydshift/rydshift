// What `prompt-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `LanguageModelExpected`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct LanguageModelExpected {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: LanguageModelMessageType,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "languages"))]
    pub languages: Option<Vec<String>>,
}

/// The dictionary `LanguageModelToolDeclaration`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct LanguageModelToolDeclaration {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "description"))]
    pub description: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inputSchema"))]
    pub input_schema: JsValue,
}

/// The enumeration `LanguageModelMessageRole`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LanguageModelMessageRole {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "system"))]
    System,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "user"))]
    User,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "assistant"))]
    Assistant,
}
