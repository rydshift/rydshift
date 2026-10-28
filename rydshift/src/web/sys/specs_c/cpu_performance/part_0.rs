// What `cpu-performance` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.cpuPerformance`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.cpuPerformance`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cpuPerformance"))]
    pub fn cpu_performance(
        &self,
        feature: crate::web::sys::features::NavigatorCpuPerformance,
    ) -> u16 {
        let _ = feature;
        match self.absent {}
    }
}
