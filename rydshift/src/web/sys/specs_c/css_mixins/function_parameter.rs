// What `css-mixins` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `FunctionParameter`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct FunctionParameter {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "defaultValue"))]
    pub default_value: Option<String>,
}
