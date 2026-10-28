// What `notifications` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GetNotificationOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GetNotificationOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "tag"))]
    pub tag: Option<String>,
}
