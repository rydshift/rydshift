// What `image-resource` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `ImageResource`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct ImageResource {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "src"))]
    pub src: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sizes"))]
    pub sizes: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
}
