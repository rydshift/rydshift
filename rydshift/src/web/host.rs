//! What the platform's values are made of in Rust: handles, any value, functions, promises.

use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

/// What stands for the platform where there is none: no value of it exists, so nothing that
/// holds one runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Absent {}

/// A type whose values are the platform's own objects.
#[cfg_attr(rydshift, rydshift_tool::web(handles))]
pub trait Handle: Clone {
    /// The object as any value of the platform.
    fn as_value(&self) -> &JsValue;
}

/// A type whose values are the platform's objects of an interface, which an object can be told
/// to be one of.
pub trait Interface: Handle {
    /// `value` as an object of the interface, if it is one.
    fn from_value(value: &JsValue) -> Option<Self>;

    /// This object as the interface `T`, if it is one; itself otherwise.
    fn dyn_into<T: Interface>(self) -> Result<T, Self> {
        match T::from_value(self.as_value()) {
            Some(cast) => Ok(cast),
            None => Err(self),
        }
    }
}

/// Any value of the platform.
#[cfg_attr(rydshift, rydshift_tool::web(value))]
pub struct JsValue {
    absent: Absent,
}

impl JsValue {
    /// Where a binding's body is reached through the value without a browser: never.
    pub(crate) fn absent(&self) -> ! {
        match self.absent {}
    }
}

impl Clone for JsValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// A value only the engines with a feature take, beside the token that proves this scope is one:
/// a member of a dictionary not every engine reads.
#[cfg_attr(rydshift, rydshift_tool::web(detected))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Detected<F, T> {
    pub feature: F,
    pub value: T,
}

impl<F, T> Detected<F, T> {
    /// `value`, which the scope `feature` was detected in takes.
    pub fn new(feature: F, value: T) -> Self {
        Detected { feature, value }
    }
}

/// Whatever the platform threw, where the specification does not say what.
#[cfg_attr(rydshift, rydshift_tool::web(value))]
pub struct JsError {
    absent: Absent,
}

impl JsError {
    /// What was thrown, as any value of the platform.
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    pub fn as_value(&self) -> &JsValue {
        match self.absent {}
    }

    /// What was thrown, as text: `name: message` of an error, the value written out otherwise.
    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "describe"))]
    pub fn describe(&self) -> String {
        match self.absent {}
    }
}

impl Clone for JsError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// A function of the platform's: what a closure becomes for the platform to call.
#[cfg_attr(rydshift, rydshift_tool::web(function))]
pub struct JsFunction {
    absent: Absent,
}

impl Clone for JsFunction {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl JsFunction {
    /// The function the platform calls `closure` through, for something of the platform's to
    /// call it: `owner`. `closure` is a boxed `dyn Fn`, `dyn FnMut` or `dyn FnOnce`, which says
    /// how the platform may call it. The platform holds it until `revoke`.
    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
    pub fn wrap<F: ?Sized + 'static>(owner: &impl Handle, closure: Box<F>) -> JsFunction {
        // Without a browser nothing holds the closure: it is dropped.
        drop(closure);
        owner.as_value().absent()
    }

    /// Lets go of the closure behind the function, which drops it: a later call panics.
    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "revoke"))]
    pub fn revoke(&self) {
        match self.absent {}
    }
}

/// A future over the platform's promise, which settles to `T`.
#[cfg_attr(rydshift, rydshift_tool::web(promise))]
pub struct Promised<T> {
    absent: Absent,
    settles: PhantomData<T>,
}

impl<T> Future for Promised<T> {
    type Output = T;

    #[cfg_attr(rydshift, rydshift_tool::web(runtime = "poll_promise"))]
    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<T> {
        let _ = (context, &self.settles);
        match self.absent {}
    }
}
