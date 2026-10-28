// What `login-status` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.login`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.login`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "login"))]
    pub fn login(&self, feature: crate::web::sys::features::NavigatorLogin) -> NavigatorLogin {
        let _ = feature;
        match self.absent {}
    }
}

/// `NavigatorLogin`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigatorLogin).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigatorLogin`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigatorLogin"))]
pub struct NavigatorLogin {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NavigatorLogin {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigatorLogin {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigatorLogin {}

impl Handle for NavigatorLogin {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigatorLogin {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigatorLogin"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigatorLogin {
    /// `NavigatorLogin.setStatus`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigatorLogin.setStatus`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setStatus", throws, promise))]
    pub fn set_status(&self, status: LoginStatus) -> Promised<Result<(), JsError>> {
        let _ = status;
        match self.absent {}
    }
}

/// The enumeration `LoginStatus`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LoginStatus {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "logged-in"))]
    LoggedIn,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "logged-out"))]
    LoggedOut,
}
