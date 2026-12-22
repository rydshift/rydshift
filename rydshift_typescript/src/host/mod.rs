//! Calls of host bindings: the operation on the platform's own objects, through the runtime's
//! `host` (the platform's global object), with each value converted where its representation
//! and the platform's differ.

mod arguments;
mod callback;
mod conversions;
mod detection;
pub(crate) mod functions;
mod output;
mod recursive;
mod registrations;
mod structures;
pub(crate) mod worker;

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::host::HostType;
use rydshift_ir::host::web::{
    Conversion, RuntimeOperation, WebCall, WebClass, WebOperation, WebType,
};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::TsCodegen;
use super::runtime::RuntimeValue;
use super::runtime::types::RuntimeType;
pub(crate) use worker::worker_modules;

/// A runtime function of `Browser`, by the name it is exported under.
#[derive(Clone, Copy)]
pub(crate) enum BrowserFunction {
    Attempt,
    DetectGlobal,
    DetectMember,
    DetectStatic,
    DetectArguments,
    Gated,
    Callback,
    Revoke,
    Describe,
    SpawnLocal,
    SpawnWorker,
    WorkerEntry,
    /// The registration of a place written for each instance of the function around it.
    ChosenWorkerEntry,
    /// The key of an instance: its type arguments' identities and its const arguments.
    InstanceKey,
    ServeWorker,
    PostMessage,
    ReceiveMessage,
    MessagePort,
    TerminateWorker,
    Promise,
    PromiseResult,
    OptionalPromise,
    PollPromise,
    Mapped,
    Optional,
    ToSequence,
    FromSequence,
    ToBytes,
    FromBytes,
    ToRecord,
    FromRecord,
    FromChar,
    FromBigint,
    ToNumber,
    ToBigint,
    ToEnumeration,
    FromEnumeration,
    Unmatched,
    IsDomException,
    IsInstance,
    IsBuffer,
    IsSequence,
}

impl BrowserFunction {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Attempt => "attempt",
            Self::DetectGlobal => "detectGlobal",
            Self::DetectMember => "detectMember",
            Self::DetectStatic => "detectStatic",
            Self::DetectArguments => "detectArguments",
            Self::Gated => "gated",
            Self::Callback => "callback",
            Self::Revoke => "revoke",
            Self::Describe => "describe",
            Self::SpawnWorker => "spawnWorker",
            Self::WorkerEntry => "workerEntry",
            Self::ChosenWorkerEntry => "chosenWorkerEntry",
            Self::InstanceKey => "instanceKey",
            Self::ServeWorker => "serveWorker",
            Self::PostMessage => "postMessage",
            Self::ReceiveMessage => "receiveMessage",
            Self::MessagePort => "messagePort",
            Self::TerminateWorker => "terminateWorker",
            Self::SpawnLocal => "spawnLocal",
            Self::Promise => "promise",
            Self::PromiseResult => "promiseResult",
            Self::OptionalPromise => "optionalPromise",
            Self::PollPromise => "pollPromise",
            Self::Mapped => "mapped",
            Self::Optional => "optional",
            Self::ToSequence => "toSequence",
            Self::FromSequence => "fromSequence",
            Self::ToBytes => "toBytes",
            Self::FromBytes => "fromBytes",
            Self::ToRecord => "toRecord",
            Self::FromRecord => "fromRecord",
            Self::FromChar => "fromChar",
            Self::FromBigint => "fromBigint",
            Self::ToNumber => "toNumber",
            Self::ToBigint => "toBigint",
            Self::ToEnumeration => "toEnumeration",
            Self::FromEnumeration => "fromEnumeration",
            Self::Unmatched => "unmatched",
            Self::IsDomException => "isDomException",
            Self::IsInstance => "isInstance",
            Self::IsBuffer => "isBuffer",
            Self::IsSequence => "isSequence",
        }
    }
}

/// Whether a conversion holds a feature proof, which makes the operation gated.
fn holds_token(conversion: &Conversion) -> bool {
    match conversion {
        Conversion::Token(_) => true,
        Conversion::Optional(inner) | Conversion::Sequence(inner) | Conversion::Record(inner) => {
            holds_token(inner)
        }
        Conversion::Recursive { value, .. } => holds_token(value),
        Conversion::Dictionary { members, .. } => {
            members.iter().any(|member| holds_token(&member.conversion))
        }
        Conversion::Union { variants, .. } => variants
            .iter()
            .any(|variant| holds_token(&variant.conversion)),
        Conversion::Arguments { fields, .. } | Conversion::Tuple(fields) => {
            fields.iter().any(holds_token)
        }
        Conversion::Callback {
            arguments, output, ..
        } => arguments.iter().any(holds_token) || holds_token(output),
        Conversion::Attempt { value, .. }
        | Conversion::Promise { value, .. }
        | Conversion::Detected { value, .. } => holds_token(value),
        Conversion::Same
        | Conversion::Char
        | Conversion::Unit
        | Conversion::Wide { .. }
        | Conversion::Bigint { .. }
        | Conversion::Bytes
        | Conversion::Enumeration { .. }
        | Conversion::Present { .. }
        | Conversion::Future
        | Conversion::Entry(_)
        | Conversion::Recurse(_) => false,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The TypeScript type of a host type: the platform's own, as the runtime declares it.
    pub(crate) fn host_type(&self, host: &HostType) -> TSType<'a> {
        match host {
            HostType::Web(web) => self.web_type(web),
            HostType::Swift(_) => {
                self.error_unplaced("rydshift: a binding of Apple's platforms came to the TypeScript back end, which does not reach them");
                self.js.ty_unknown()
            }
        }
    }

    fn web_type(&self, web: &WebType) -> TSType<'a> {
        match web {
            WebType::Interface(name) => {
                self.runtime_types.borrow_mut().insert(RuntimeType::Host);
                let namespace = self.runtime_local(RuntimeType::Host.as_str());
                self.js.ty_ref(&format!("{namespace}.{name}"), Vec::new())
            }
            WebType::Value => self.js.ty_unknown(),
            WebType::Function => self.runtime_type(RuntimeType::HostFunction),
            WebType::Runtime { class, arguments } => self.runtime_type_with_arguments(
                match class {
                    WebClass::Promise => RuntimeType::PromiseFuture,
                    WebClass::Worker => RuntimeType::SpawnedWorker,
                    WebClass::WorkerScope => RuntimeType::WorkerScope,
                },
                arguments
                    .iter()
                    .map(|argument| self.compile_type(argument))
                    .collect(),
            ),
        }
    }

    /// `Browser.function`.
    pub(crate) fn browser(&self, function: BrowserFunction) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Browser, function.as_str())
    }

    /// `host.name`: something the platform's global object holds.
    fn host_global(&self, name: &str) -> JsExpression<'a> {
        self.js.member(self.runtime(RuntimeValue::HostGlobal), name)
    }

    /// The call of a host binding with `arguments`, giving a value of `output`.
    pub(crate) fn host_call(
        &self,
        call: &WebCall,
        proofs: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        if arguments.len() != call.operands.len() {
            return self.rejected(span, "rydshift: a host call without its operands");
        }
        // A feature's token is what rustc checks the caller has; nothing on the platform takes it.
        let handed: Vec<(&Expression, &Conversion)> = arguments
            .iter()
            .copied()
            .zip(&call.operands)
            .filter(|(_, conversion)| !matches!(conversion, Conversion::Token(_)))
            .collect();
        let compiled = self.operands(
            &handed
                .iter()
                .map(|(argument, _)| *argument)
                .collect::<Vec<_>>(),
        );
        // A worker's messages are the program's own values, which its wire writes.
        let messages = matches!(
            call.operation,
            WebOperation::Runtime(RuntimeOperation::PostMessage | RuntimeOperation::ReceiveMessage)
        );
        let mut values = if messages {
            compiled
        } else {
            self.handed_values(compiled, &handed, span)
        };
        let spread = if call.variadic { values.pop() } else { None };
        let operand_types: Vec<&Type> = handed.iter().map(|(argument, _)| &argument.ty).collect();
        let Some(operation) =
            self.host_operation(call, values, spread, &operand_types, proofs, span)
        else {
            return self.js.undefined();
        };
        if messages {
            return operation;
        }
        self.received_output(operation, &call.output, &call.operation, output, span)
    }

    /// The operation itself, on values already the platform's.
    fn host_operation(
        &self,
        call: &WebCall,
        values: Vec<JsExpression<'a>>,
        spread: Option<JsExpression<'a>>,
        operand_types: &[&Type],
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        // A member the call needs a feature's token for is one an engine may lack, which the
        // declarations say: it is reached through the runtime, which narrows it.
        let gated = call.operands.iter().any(holds_token);
        let reach = |object: JsExpression<'a>, name: &str| self.reached(object, name, gated);
        let mut values = values.into_iter();
        let mut receiver = || match values.next() {
            Some(value) => Some(value),
            None => {
                self.error(span, "rydshift: a host operation on an object without it");
                None
            }
        };
        Some(match &call.operation {
            WebOperation::Method(name) => {
                let object = receiver()?;
                self.method_call(object, name, values.collect(), spread, gated)
            }
            WebOperation::Getter(name) => reach(receiver()?, name),
            WebOperation::Setter(name) => {
                let object = receiver()?;
                let value = values.next()?;
                js.assign(js.target_member(object, name), value)
            }
            WebOperation::StaticMethod { interface, member } => {
                let scope = receiver()?;
                self.method_call(
                    self.scope_member(scope, interface),
                    member,
                    values.collect(),
                    spread,
                    gated,
                )
            }
            WebOperation::StaticGetter { interface, member } => {
                reach(self.scope_member(receiver()?, interface), member)
            }
            WebOperation::Constructor(interface) => {
                let scope = receiver()?;
                js.construct(
                    self.scope_member(scope, interface),
                    values.collect::<Vec<_>>(),
                )
            }
            WebOperation::Global(name) => self.host_global(name),
            WebOperation::Namespace { namespace, member } => {
                let scope = receiver()?;
                self.invoked(
                    js.member(self.scope_member(scope, namespace), member),
                    values.collect(),
                    spread,
                )
            }
            WebOperation::Upcast | WebOperation::Identity => receiver()?,
            WebOperation::InstanceOf(interface) => {
                let object = self.temp("object");
                let test = self.is_instance(js.ident(&object), interface);
                js.call(
                    self.browser(BrowserFunction::Mapped),
                    [
                        receiver()?,
                        js.arrow_expr(
                            vec![super::js::Param {
                                name: object.clone(),
                                ty: None,
                                optional: false,
                            }],
                            js.conditional(test, js.ident(&object), js.null()),
                        ),
                    ],
                )
            }
            WebOperation::Same => {
                let left = receiver()?;
                let right = values.next()?;
                js.binary(left, oxc_ast::ast::BinaryOperator::StrictEquality, right)
            }
            WebOperation::Detect(detection) => self.detection(receiver()?, detection),
            // The scope makes no difference to the function a closure becomes.
            WebOperation::Runtime(RuntimeOperation::Callback) => {
                let _scope = receiver()?;
                values.next()?
            }
            WebOperation::Runtime(RuntimeOperation::Revoke) => {
                js.call(self.browser(BrowserFunction::Revoke), [receiver()?])
            }
            WebOperation::Runtime(RuntimeOperation::Describe) => {
                js.call(self.browser(BrowserFunction::Describe), [receiver()?])
            }
            WebOperation::Runtime(RuntimeOperation::Spawn) => {
                let scope = receiver()?;
                let future = values.next()?;
                let Some(proof) = proofs.first() else {
                    self.error(
                        span,
                        "rydshift: a spawned future without the record that polls it",
                    );
                    return None;
                };
                let record = self.trait_record(proof, span)?;
                let drop = operand_types
                    .get(1)
                    .and_then(|future_type| self.drop_function(future_type));
                js.call(
                    self.browser(BrowserFunction::SpawnLocal),
                    [scope, future, record].into_iter().chain(drop),
                )
            }
            WebOperation::Runtime(RuntimeOperation::PollPromise) => {
                let future = receiver()?;
                let context = values.next()?;
                js.call(
                    self.browser(BrowserFunction::PollPromise),
                    [future, context],
                )
            }
            // The worker's constructor is global wherever a worker can be spawned.
            WebOperation::Runtime(RuntimeOperation::SpawnWorker) => {
                let _scope = receiver()?;
                let value = values.next()?;
                let entry = call.operands.iter().find_map(|operand| {
                    if let Conversion::Entry(entry) = operand {
                        Some(entry)
                    } else {
                        None
                    }
                });
                let Some(entry) = entry else {
                    self.error(span, "rydshift: a worker spawned without its function");
                    return None;
                };
                self.spawn_worker(entry, value, span)
            }
            WebOperation::Runtime(RuntimeOperation::PostMessage) => {
                let side = receiver()?;
                let message = values.next()?;
                js.call(self.browser(BrowserFunction::PostMessage), [side, message])
            }
            WebOperation::Runtime(RuntimeOperation::ReceiveMessage) => {
                let side = receiver()?;
                let event = values.next()?;
                js.call(self.browser(BrowserFunction::ReceiveMessage), [side, event])
            }
            WebOperation::Runtime(RuntimeOperation::MessagePort) => {
                js.call(self.browser(BrowserFunction::MessagePort), [receiver()?])
            }
            WebOperation::Runtime(RuntimeOperation::TerminateWorker) => js.call(
                self.browser(BrowserFunction::TerminateWorker),
                [receiver()?],
            ),
        })
    }

    /// `callee(..arguments, ..spread)`.
    fn invoked(
        &self,
        callee: JsExpression<'a>,
        arguments: Vec<JsExpression<'a>>,
        spread: Option<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        match spread {
            Some(rest) => self.js.call_spreading(callee, arguments, rest),
            None => self.js.call(callee, arguments),
        }
    }

    /// A constructor or a namespace of `scope`. The declarations make each optional, as
    /// TypeScript's own library has none on a scope's interface, so the runtime narrows it.
    fn scope_member(&self, scope: JsExpression<'a>, name: &str) -> JsExpression<'a> {
        self.js.call(
            self.browser(BrowserFunction::Gated),
            [scope, self.js.string(name)],
        )
    }

    /// `object.name`, through `Browser.gated` where an engine may lack the member.
    fn reached(&self, object: JsExpression<'a>, name: &str, gated: bool) -> JsExpression<'a> {
        let js = &self.js;
        if gated {
            js.call(
                self.browser(BrowserFunction::Gated),
                [object, js.string(name)],
            )
        } else {
            js.member(object, name)
        }
    }

    /// `object.name(..)`. A method an engine may lack is reached through the runtime and called
    /// with `object`, bound once, as `this`.
    fn method_call(
        &self,
        object: JsExpression<'a>,
        name: &str,
        arguments: Vec<JsExpression<'a>>,
        spread: Option<JsExpression<'a>>,
        gated: bool,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if !gated {
            return self.invoked(js.member(object, name), arguments, spread);
        }
        let bound = self.temp("object");
        let callee = js.member(self.reached(js.ident(&bound), name, true), "call");
        let called = self.invoked(
            callee,
            std::iter::once(js.ident(&bound)).chain(arguments).collect(),
            spread,
        );
        let arrow = js.arrow_expr(
            vec![super::js::Param {
                name: bound,
                ty: None,
                optional: false,
            }],
            called,
        );
        js.call(self.browser(BrowserFunction::Mapped), [object, arrow])
    }
}
