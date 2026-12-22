//! The binding of an island function that tracks its caller.

use rydshift_ir::item::Function;

use crate::TsCodegen;
use crate::js::Function as JsFunction;
use crate::locations::caller_parameter;
use crate::runtime::RuntimeValue;
use crate::runtime::island::IslandMember;

impl<'a> TsCodegen<'_, 'a> {
    /// `binding`, of `function`, as it is where `function` tracks its caller: it takes where it is
    /// called, which a panic the island locates at its call of the function began at.
    pub(crate) fn tracked_binding(
        &self,
        function: &Function,
        mut binding: JsFunction<'a>,
    ) -> JsFunction<'a> {
        if !function.caller.tracks() {
            return binding;
        }
        binding.params.push(self.caller_param());
        let call = self
            .js
            .arrow(Vec::new(), None, std::mem::take(&mut binding.body));
        binding.body = vec![self.js.ret(Some(self.js.call(
            self.runtime_member(RuntimeValue::Island, IslandMember::Tracked.as_str()),
            [self.js.ident(&caller_parameter()), call],
        )))];
        binding
    }
}
