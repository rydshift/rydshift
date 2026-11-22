//! The conformer a trait object of the crate's crosses a call to generic code as, where the two
//! sides hold a closure the object names otherwise: a struct of the object protocol generic at
//! the types the object fixes, each requirement of which calls a closure it is made with, which
//! the call hands it, made of the original object with what each method takes crossed back and
//! what it gives crossed (`generics/crossed/objects.rs`). The module declares one per trait it
//! crosses an object of.

use rydshift_ir::symbol::{SpanId, SymbolId};

use super::support::{any_requirement, drop_requirement, format_requirement};
use super::{associated_parameters, format_method_name, object_method_name, param};
use crate::SwiftCodegen;
use crate::items::objects::layout::layout_requirement;
use crate::items::objects::shape::{Formatted, Inherited, ObjectMethod, ObjectShape, Receiver};
use crate::paths;
use crate::runtime::thrown::panic_type;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Statement, Type as SwiftType,
};

/// What crosses a trait object of a trait of the crate's: its shape, and the conformer the module
/// declares of it, made with one closure for each of `members` in their order.
pub(crate) struct CrossedObject<'ir> {
    pub(crate) shape: ObjectShape<'ir>,
    /// The conformer's type, without the types it is generic at.
    pub(crate) path: Vec<String>,
    pub(crate) members: Vec<CrossedMember>,
}

/// A requirement of an object protocol a crossed conformer calls a closure for, which it is made
/// with under `label`.
pub(crate) enum CrossedMember {
    /// The method at `index` of the shape's methods, by the name the protocol requires it by.
    Method {
        label: String,
        index: usize,
        requirement: String,
    },
    Drop {
        label: String,
    },
    Layout {
        label: String,
    },
    Format {
        label: String,
        requirement: String,
    },
    Any {
        label: String,
    },
}

impl CrossedMember {
    pub(crate) fn label(&self) -> &str {
        match self {
            CrossedMember::Method { label, .. }
            | CrossedMember::Drop { label }
            | CrossedMember::Layout { label }
            | CrossedMember::Format { label, .. }
            | CrossedMember::Any { label } => label,
        }
    }
}

/// What no crossed conformer is written of: a trait whose object holds what the conformer does
/// not forward, or a method whose requirement it cannot hold as a closure.
const UNCROSSED: &str = "a trait object handed to or given back by generic code that takes a closure it names as a function, where its trait has a supertrait of the crate's or `Iterator`, or a method of it takes `self: Rc<Self>` or a place handed `inout`";

fn crossed_name(requirement: &str) -> String {
    format!("{requirement}_crossing")
}

impl<'ir> SwiftCodegen<'ir> {
    /// What crosses a trait object of the trait `symbol`, its conformer declared in the module
    /// the first time.
    pub(crate) fn crossed_object(
        &self,
        symbol: SymbolId,
        span: SpanId,
    ) -> Option<CrossedObject<'ir>> {
        let shape = self.object_shape_at(symbol, Some(span))?;
        let forwarded = shape
            .supertraits
            .iter()
            .all(|supertrait| matches!(supertrait.inherited, Inherited::Any));
        let held = shape.methods.iter().all(|method| {
            !matches!(method.receiver, Receiver::Counted)
                && (1..method.method.params.len()).all(|position| {
                    crate::items::inout::requirement_place(method.method, position).is_none()
                })
        });
        if !forwarded || !held {
            return self.unsupported(Some(span), UNCROSSED);
        }
        let trait_name = self.symbol_name(symbol)?;
        let mut members = Vec::new();
        for (index, method) in shape.methods.iter().enumerate() {
            let requirement = object_method_name(&trait_name, &method.name);
            members.push(CrossedMember::Method {
                label: crossed_name(&requirement),
                index,
                requirement,
            });
        }
        for formatted in &shape.formats {
            let requirement = format_method_name(*formatted).to_owned();
            members.push(CrossedMember::Format {
                label: crossed_name(&requirement),
                requirement,
            });
        }
        if !shape.supertraits.is_empty() {
            members.push(CrossedMember::Any {
                label: "dynAny_crossing".to_owned(),
            });
        }
        members.push(CrossedMember::Drop {
            label: "drop_crossing".to_owned(),
        });
        members.push(CrossedMember::Layout {
            label: "layout_crossing".to_owned(),
        });
        let known = self
            .crossed_objects
            .borrow()
            .iter()
            .position(|(declared, _)| *declared == symbol);
        let index = match known {
            Some(index) => index,
            None => {
                let index = self.crossed_objects.borrow().len();
                let declaration = self.crossed_object_declaration(
                    &shape,
                    &members,
                    &crossed_object_name(index),
                    span,
                )?;
                self.crossed_objects
                    .borrow_mut()
                    .push((symbol, declaration));
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(crossed_object_name(index));
        Some(CrossedObject {
            shape,
            path,
            members,
        })
    }

    fn crossed_object_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        members: &[CrossedMember],
        name: &str,
        span: SpanId,
    ) -> Option<Declaration> {
        let opened = associated_parameters(shape);
        let mut declared = Vec::new();
        let mut implemented = Vec::new();
        for member in members {
            let requirement = match member {
                CrossedMember::Method { index, .. } => {
                    let method: &ObjectMethod<'_> = shape.methods.get(*index)?;
                    let signature = self.vtable_signature(method, shape, &opened, Some(span))?;
                    SwiftFunction {
                        name: String::new(),
                        is_static: false,
                        generics: Vec::new(),
                        params: signature
                            .params
                            .into_iter()
                            .enumerate()
                            .map(|(position, (ty, _))| param(&format!("param{position}"), ty))
                            .collect(),
                        throws: Some(crate::runtime::thrown::panics()),
                        output: signature.output,
                        requirements: Vec::new(),
                        body: None,
                    }
                }
                CrossedMember::Drop { .. } => drop_requirement(),
                CrossedMember::Layout { .. } => layout_requirement(),
                CrossedMember::Format { requirement, .. } => {
                    let formatted = if requirement == format_method_name(Formatted::Display) {
                        Formatted::Display
                    } else {
                        Formatted::Debug
                    };
                    format_requirement(formatted)
                }
                CrossedMember::Any { .. } => any_requirement(),
            };
            let name = match member {
                CrossedMember::Method { requirement, .. }
                | CrossedMember::Format { requirement, .. } => requirement.clone(),
                CrossedMember::Drop { .. }
                | CrossedMember::Layout { .. }
                | CrossedMember::Any { .. } => requirement.name.clone(),
            };
            declared.push(Declaration::Stored {
                name: member.label().to_owned(),
                ty: SwiftType::Function {
                    params: requirement
                        .params
                        .iter()
                        .map(|taken| taken.ty.clone())
                        .collect(),
                    throws: requirement.throws.as_ref().map(|_| Box::new(panic_type())),
                    output: Box::new(requirement.output.clone()),
                },
            });
            let called = Expression::SelfValue.member(member.label()).call(
                requirement
                    .params
                    .iter()
                    .map(|taken| Expression::name(&taken.name))
                    .collect(),
            );
            let called = if requirement.throws.is_some() {
                called.tried()
            } else {
                called
            };
            implemented.push(Declaration::Function(SwiftFunction {
                name,
                body: Some(vec![Statement::Return(Some(called))]),
                ..requirement
            }));
        }
        declared.extend(implemented);
        let (mut protocol, protocol_name) = self.object_protocol_name(shape.symbol, Some(span))?;
        protocol.push(protocol_name);
        Some(Declaration::GenericStruct {
            name: name.to_owned(),
            generics: shape
                .associated
                .iter()
                .map(|associated| Generic {
                    name: associated.name.clone(),
                    conforms: None,
                })
                .collect(),
            conforms: vec![SwiftType::Named {
                path: protocol,
                arguments: Vec::new(),
            }],
            requirements: Vec::new(),
            members: declared,
        })
    }

    /// The crossed conformers the module declares.
    pub(crate) fn crossed_object_declarations(&self) -> Vec<Declaration> {
        self.crossed_objects
            .take()
            .into_iter()
            .map(|(_, declaration)| declaration)
            .collect()
    }
}

fn crossed_object_name(index: usize) -> String {
    format!("_CrossedObject{index}")
}
