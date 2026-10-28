// What `observable` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Observable {
    /// `Observable.every`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.every`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "every", throws, promise))]
    pub fn every(&self, predicate: &JsFunction) -> Promised<Result<bool, JsError>> {
        let _ = predicate;
        match self.absent {}
    }

    /// `Observable.every`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.every`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "every", throws, promise))]
    pub fn every_with_options(
        &self,
        predicate: &JsFunction,
        options: &SubscribeOptions,
    ) -> Promised<Result<bool, JsError>> {
        let _ = (predicate, options);
        match self.absent {}
    }

    /// `Observable.first`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.first`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "first", throws, promise))]
    pub fn first(&self) -> Promised<Result<JsValue, JsError>> {
        match self.absent {}
    }

    /// `Observable.first`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.first`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "first", throws, promise))]
    pub fn first_with_options(
        &self,
        options: &SubscribeOptions,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `Observable.last`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.last`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "last", throws, promise))]
    pub fn last(&self) -> Promised<Result<JsValue, JsError>> {
        match self.absent {}
    }

    /// `Observable.last`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.last`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "last", throws, promise))]
    pub fn last_with_options(
        &self,
        options: &SubscribeOptions,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `Observable.find`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.find`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "find", throws, promise))]
    pub fn find(&self, predicate: &JsFunction) -> Promised<Result<JsValue, JsError>> {
        let _ = predicate;
        match self.absent {}
    }

    /// `Observable.find`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.find`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "find", throws, promise))]
    pub fn find_with_options(
        &self,
        predicate: &JsFunction,
        options: &SubscribeOptions,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = (predicate, options);
        match self.absent {}
    }

    /// `Observable.some`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.some`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "some", throws, promise))]
    pub fn some(&self, predicate: &JsFunction) -> Promised<Result<bool, JsError>> {
        let _ = predicate;
        match self.absent {}
    }

    /// `Observable.some`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.some`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "some", throws, promise))]
    pub fn some_with_options(
        &self,
        predicate: &JsFunction,
        options: &SubscribeOptions,
    ) -> Promised<Result<bool, JsError>> {
        let _ = (predicate, options);
        match self.absent {}
    }
}

impl Observable {
    /// `Observable.reduce`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.reduce`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reduce", throws, promise))]
    pub fn reduce(&self, reducer: &JsFunction) -> Promised<Result<JsValue, JsError>> {
        let _ = reducer;
        match self.absent {}
    }

    /// `Observable.reduce`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.reduce`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reduce", throws, promise))]
    pub fn reduce_with_initial_value(
        &self,
        reducer: &JsFunction,
        initial_value: &JsValue,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = (reducer, initial_value);
        match self.absent {}
    }

    /// `Observable.reduce`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.reduce`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reduce", throws, promise))]
    pub fn reduce_with_initial_value_and_options(
        &self,
        reducer: &JsFunction,
        initial_value: &JsValue,
        options: &SubscribeOptions,
    ) -> Promised<Result<JsValue, JsError>> {
        let _ = (reducer, initial_value, options);
        match self.absent {}
    }
}

/// The dictionary `ObservableEventListenerOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ObservableEventListenerOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "capture"))]
    pub capture: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "passive"))]
    pub passive: Option<bool>,
}

/// The dictionary `SubscriptionObserver`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SubscriptionObserver {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "next"))]
    pub next: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "complete"))]
    pub complete: Option<JsFunction>,
}

/// The dictionary `SubscribeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SubscribeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `ObservableInspector`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ObservableInspector {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "next"))]
    pub next: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "complete"))]
    pub complete: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "subscribe"))]
    pub subscribe: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "abort"))]
    pub abort: Option<JsFunction>,
}
