// What `local-network-access` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Request {
    /// `Request.targetAddressSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Request.targetAddressSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "targetAddressSpace"))]
    pub fn target_address_space(
        &self,
        feature: crate::web::sys::features::RequestTargetAddressSpace,
    ) -> IpAddressSpace {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `IPAddressSpace`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IpAddressSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "public"))]
    Public,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "local"))]
    Local,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "loopback"))]
    Loopback,
}
