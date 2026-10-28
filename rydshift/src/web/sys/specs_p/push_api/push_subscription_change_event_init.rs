// What `push-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `PushSubscriptionChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PushSubscriptionChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "newSubscription"))]
    pub new_subscription: Option<PushSubscription>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "oldSubscription"))]
    pub old_subscription: Option<PushSubscription>,
}

/// The dictionary `PushSubscriptionKeys`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PushSubscriptionKeys {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "p256dh"))]
    pub p_256_dh: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "auth"))]
    pub auth: Option<String>,
}
