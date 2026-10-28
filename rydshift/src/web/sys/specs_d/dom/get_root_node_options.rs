// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GetRootNodeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GetRootNodeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
}

/// The dictionary `ElementCreationOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ElementCreationOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "customElementRegistry"))]
    pub custom_element_registry: Option<Option<CustomElementRegistry>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "is"))]
    pub is: Option<String>,
}

/// The dictionary `ImportNodeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ImportNodeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "customElementRegistry"))]
    pub custom_element_registry: Option<CustomElementRegistry>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "selfOnly"))]
    pub self_only: Option<bool>,
}

/// The enumeration `ShadowRootMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ShadowRootMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "open"))]
    Open,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
}

/// The enumeration `SlotAssignmentMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SlotAssignmentMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "manual"))]
    Manual,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "named"))]
    Named,
}

/// The dictionary `ShadowRootInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct ShadowRootInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mode"))]
    pub mode: ShadowRootMode,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "delegatesFocus"))]
    pub delegates_focus: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "serializable"))]
    pub serializable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "slotAssignment"))]
    pub slot_assignment: Option<SlotAssignmentMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clonable"))]
    pub clonable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "customElementRegistry"))]
    pub custom_element_registry: Option<Option<CustomElementRegistry>>,
}

/// The dictionary `StaticRangeInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct StaticRangeInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "startContainer"))]
    pub start_container: Node,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "startOffset"))]
    pub start_offset: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endContainer"))]
    pub end_container: Node,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endOffset"))]
    pub end_offset: u32,
}
