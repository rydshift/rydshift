// What `observable` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Observable {
    /// `new Observable(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.Observable`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Observable"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::Observable,
        callback: &JsFunction,
    ) -> Observable {
        let _ = (feature, callback);
        match scope.absent {}
    }

    /// `Observable.subscribe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.subscribe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "subscribe", throws))]
    pub fn subscribe(&self) -> Result<(), ObservableSubscribeError> {
        match self.absent {}
    }

    /// `Observable.subscribe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.subscribe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "subscribe", throws))]
    pub fn subscribe_with_observer(
        &self,
        observer: ObserverUnion,
    ) -> Result<(), ObservableSubscribeError> {
        let _ = observer;
        match self.absent {}
    }

    /// `Observable.subscribe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.subscribe`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "subscribe", throws))]
    pub fn subscribe_with_observer_and_options(
        &self,
        observer: ObserverUnion,
        options: &SubscribeOptions,
    ) -> Result<(), ObservableSubscribeError> {
        let _ = (observer, options);
        match self.absent {}
    }

    /// `Observable.from`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.from_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Observable.from", throws)
    )]
    pub fn from(
        scope: &Global,
        feature: crate::web::sys::features::Observable,
        value: &JsValue,
    ) -> Result<Observable, JsError> {
        let _ = (feature, value);
        match scope.absent {}
    }

    /// `Observable.takeUntil`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.takeUntil`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "takeUntil", throws))]
    pub fn take_until(&self, value: &JsValue) -> Result<Observable, JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Observable.map`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.map`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "map", throws))]
    pub fn map(&self, mapper: &JsFunction) -> Result<Observable, ObservableMapError> {
        let _ = mapper;
        match self.absent {}
    }

    /// `Observable.filter`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.filter`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "filter", throws))]
    pub fn filter(&self, predicate: &JsFunction) -> Result<Observable, ObservableFilterError> {
        let _ = predicate;
        match self.absent {}
    }

    /// `Observable.take`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.take`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "take", throws))]
    pub fn take(&self, amount: u64) -> Result<Observable, ObservableTakeError> {
        let _ = amount;
        match self.absent {}
    }

    /// `Observable.drop`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.drop`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drop", throws))]
    pub fn drop(&self, amount: u64) -> Result<Observable, ObservableDropError> {
        let _ = amount;
        match self.absent {}
    }
}

impl Observable {
    /// `Observable.flatMap`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.flatMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "flatMap", throws))]
    pub fn flat_map(&self, mapper: &JsFunction) -> Result<Observable, JsError> {
        let _ = mapper;
        match self.absent {}
    }

    /// `Observable.switchMap`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.switchMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "switchMap", throws))]
    pub fn switch_map(&self, mapper: &JsFunction) -> Result<Observable, JsError> {
        let _ = mapper;
        match self.absent {}
    }

    /// `Observable.inspect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.inspect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "inspect", throws))]
    pub fn inspect(&self) -> Result<Observable, ObservableInspectError> {
        match self.absent {}
    }

    /// `Observable.inspect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.inspect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "inspect", throws))]
    pub fn inspect_with_inspector_union(
        &self,
        inspector_union: ObservableInspectorUnion,
    ) -> Result<Observable, ObservableInspectError> {
        let _ = inspector_union;
        match self.absent {}
    }

    /// `Observable.catch`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.catch`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "catch", throws))]
    pub fn catch(&self, callback: &JsFunction) -> Result<Observable, JsError> {
        let _ = callback;
        match self.absent {}
    }

    /// `Observable.finally`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.finally`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "finally", throws))]
    pub fn finally(&self, callback: &JsFunction) -> Result<Observable, ObservableFinallyError> {
        let _ = callback;
        match self.absent {}
    }

    /// `Observable.toArray`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.toArray`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toArray", throws, promise))]
    pub fn to_array(&self) -> Promised<Result<Vec<JsValue>, JsError>> {
        match self.absent {}
    }

    /// `Observable.toArray`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.toArray`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toArray", throws, promise))]
    pub fn to_array_with_options(
        &self,
        options: &SubscribeOptions,
    ) -> Promised<Result<Vec<JsValue>, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `Observable.forEach`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.forEach`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forEach", throws, promise))]
    pub fn for_each(&self, callback: &JsFunction) -> Promised<Result<(), JsError>> {
        let _ = callback;
        match self.absent {}
    }

    /// `Observable.forEach`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Observable.forEach`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forEach", throws, promise))]
    pub fn for_each_with_options(
        &self,
        callback: &JsFunction,
        options: &SubscribeOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (callback, options);
        match self.absent {}
    }
}
