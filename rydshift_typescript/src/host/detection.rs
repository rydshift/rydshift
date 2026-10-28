//! Whether the scope has a feature: a global, a member of an interface, or a member of a
//! dictionary or a value of an enumeration an operation takes, which a probe calls the operation
//! to learn, stopped before it runs.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::host::web::{ArgumentProbe, Detection, ProbeValue, ProbedCall};

use super::super::TsCodegen;
use super::BrowserFunction;

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `target` has a feature: the scope, or for a probe of a method the object.
    pub(super) fn detection(
        &self,
        target: JsExpression<'a>,
        detection: &Detection,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (function, arguments) = match detection {
            Detection::Global(name) => (BrowserFunction::DetectGlobal, vec![js.string(name)]),
            Detection::Member { interface, member } => (
                BrowserFunction::DetectMember,
                vec![js.string(interface), js.string(member)],
            ),
            Detection::StaticMember { interface, member } => (
                BrowserFunction::DetectStatic,
                vec![js.string(interface), js.string(member)],
            ),
            Detection::Arguments(probes) => (
                BrowserFunction::DetectArguments,
                vec![self.js.array(probes.iter().map(|probe| self.probe(probe)))],
            ),
        };
        js.call(
            self.browser(function),
            std::iter::once(target).chain(arguments),
        )
    }

    /// A probe, as `Browser.detectArguments` takes it.
    fn probe(&self, probe: &ArgumentProbe) -> JsExpression<'a> {
        let js = &self.js;
        let call = match &probe.call {
            ProbedCall::Constructor { interface } => js.object([
                ("kind".to_string(), js.string("constructor")),
                ("interface".to_string(), js.string(interface)),
            ]),
            ProbedCall::Static { interface, member } => js.object([
                ("kind".to_string(), js.string("static")),
                ("interface".to_string(), js.string(interface)),
                ("member".to_string(), js.string(member)),
            ]),
            ProbedCall::Method { member } => js.object([
                ("kind".to_string(), js.string("method")),
                ("member".to_string(), js.string(member)),
            ]),
        };
        let route =
            js.array(probe.route.iter().map(|level| {
                js.object([
                    ("member".to_string(), js.string(&level.member)),
                    (
                        "before".to_string(),
                        js.array(level.before.iter().map(|(name, value)| {
                            js.array([js.string(name), self.probe_value(value)])
                        })),
                    ),
                ])
            }));
        let value = probe
            .value
            .as_deref()
            .map_or_else(|| js.undefined(), |value| js.string(value));
        js.object([
            ("call".to_string(), call),
            (
                "leading".to_string(),
                js.array(probe.leading.iter().map(|value| self.probe_value(value))),
            ),
            ("route".to_string(), route),
            ("value".to_string(), value),
            ("trailing".to_string(), js.number(f64::from(probe.trailing))),
        ])
    }

    fn probe_value(&self, value: &ProbeValue) -> JsExpression<'a> {
        let js = &self.js;
        match value {
            ProbeValue::Undefined => js.undefined(),
            ProbeValue::Null => js.null(),
            ProbeValue::False => js.bool(false),
            ProbeValue::Zero => js.number(0.0),
            ProbeValue::Text(text) => js.string(text),
            ProbeValue::Sequence => js.array([]),
            ProbeValue::Function => js.arrow_expr(Vec::new(), js.undefined()),
            ProbeValue::Object(members) => js.object(
                members
                    .iter()
                    .map(|(name, member)| (name.clone(), self.probe_value(member))),
            ),
        }
    }
}
