//! A function pointer generic code takes as a function. The callee is lent the function the
//! pointer holds, and the pointer it gives back is the one it was lent as: the address the
//! caller reads of what the callee holds, at the callee's form, is recorded beside the pointer's
//! as the value crosses, and read back as it returns.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::{Instantiation, Toward};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// `value`, of `declared`, a parameter the callee takes as a function that the call
    /// instantiates at a function pointer, as the side `toward` holds it: none where it is not.
    pub(super) fn crossed_pointer(
        &mut self,
        value: &SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Type::Parameter(param) = declared else {
            return Some(None);
        };
        if !instantiation
            .erased
            .iter()
            .any(|erased| erased.param == *param)
        {
            return Some(None);
        }
        let Type::Function {
            params,
            output,
            captures: Captures::Pointer,
            cloning,
            caller,
        } = instantiation.instantiated(declared)
        else {
            return Some(None);
        };
        // The same crossing of the function the pointer holds.
        let function = Type::Function {
            params,
            output,
            captures: Captures::None,
            cloning,
            caller,
        };
        let mut plain = instantiation.clone();
        for (each, argument) in plain.params.iter().zip(plain.arguments.iter_mut()) {
            if each.id == *param {
                *argument = function.clone();
            }
        }
        let held = self.module.callee_type(declared, instantiation, span)?;
        let addresses = || Runtime::FnAddresses.value();
        Some(Some(match toward {
            Toward::Callee => {
                let pointer = self.settle(value.clone(), out);
                let lent = self.crossed(
                    pointer.clone().member("function"),
                    declared,
                    &plain,
                    toward,
                    span,
                    out,
                )?;
                let lent = self.settle(lent, out);
                let read = self.held_address(lent.clone(), held);
                out.push(Statement::Expression(addresses().member("lent").call_with(
                    vec![
                        crate::swift::Argument {
                            label: None,
                            value: pointer.member("address"),
                        },
                        crate::swift::Argument {
                            label: Some("as".to_owned()),
                            value: read,
                        },
                    ],
                )));
                lent
            }
            Toward::Caller => {
                let given = self.settle(value.clone(), out);
                let read = self.held_address(given.clone(), held);
                let address = addresses().member("given").call(vec![read]);
                let function = self.crossed(given, declared, &plain, toward, span, out)?;
                Runtime::FnPointer.value().call(vec![address, function])
            }
        }))
    }
}
