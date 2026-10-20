// What `long-animation-frames` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PerformanceScriptTiming {
    /// `PerformanceScriptTiming.startTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "startTime"))]
    pub fn start_time(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.duration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.entryType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "entryType"))]
    pub fn entry_type(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.invokerType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.invokerType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "invokerType"))]
    pub fn invoker_type(&self) -> ScriptInvokerType {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.invoker`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.invoker`).
    #[cfg_attr(rydshift, rydshift::host(getter = "invoker"))]
    pub fn invoker(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.executionStart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.executionStart`).
    #[cfg_attr(rydshift, rydshift::host(getter = "executionStart"))]
    pub fn execution_start(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.sourceURL`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.sourceURL`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceURL"))]
    pub fn source_url(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.sourceFunctionName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.sourceFunctionName`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceFunctionName"))]
    pub fn source_function_name(&self) -> String {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.sourceCharPosition`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.sourceCharPosition`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceCharPosition"))]
    pub fn source_char_position(&self) -> i64 {
        match self.absent {}
    }
}

impl PerformanceScriptTiming {
    /// `PerformanceScriptTiming.pauseDuration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.pauseDuration`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pauseDuration"))]
    pub fn pause_duration(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.forcedStyleAndLayoutDuration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.forcedStyleAndLayoutDuration`).
    #[cfg_attr(rydshift, rydshift::host(getter = "forcedStyleAndLayoutDuration"))]
    pub fn forced_style_and_layout_duration(&self) -> f64 {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.window`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.window`).
    #[cfg_attr(rydshift, rydshift::host(getter = "window"))]
    pub fn window(&self) -> Option<Window> {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.windowAttribution`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.windowAttribution`).
    #[cfg_attr(rydshift, rydshift::host(getter = "windowAttribution"))]
    pub fn window_attribution(&self) -> ScriptWindowAttribution {
        match self.absent {}
    }

    /// `PerformanceScriptTiming.toJSON`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// The enumeration `ScriptInvokerType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScriptInvokerType {
    #[cfg_attr(rydshift, rydshift::host(value = "classic-script"))]
    ClassicScript,
    #[cfg_attr(rydshift, rydshift::host(value = "module-script"))]
    ModuleScript,
    #[cfg_attr(rydshift, rydshift::host(value = "event-listener"))]
    EventListener,
    #[cfg_attr(rydshift, rydshift::host(value = "user-callback"))]
    UserCallback,
    #[cfg_attr(rydshift, rydshift::host(value = "resolve-promise"))]
    ResolvePromise,
    #[cfg_attr(rydshift, rydshift::host(value = "reject-promise"))]
    RejectPromise,
}

/// The enumeration `ScriptWindowAttribution`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScriptWindowAttribution {
    #[cfg_attr(rydshift, rydshift::host(value = "self"))]
    SelfValue,
    #[cfg_attr(rydshift, rydshift::host(value = "descendant"))]
    Descendant,
    #[cfg_attr(rydshift, rydshift::host(value = "ancestor"))]
    Ancestor,
    #[cfg_attr(rydshift, rydshift::host(value = "same-page"))]
    SamePage,
    #[cfg_attr(rydshift, rydshift::host(value = "other"))]
    Other,
}
