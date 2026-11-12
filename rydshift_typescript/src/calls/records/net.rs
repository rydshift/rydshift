//! The addresses beside each other: an `IpAddr` compared with one version's address, and the
//! conversions between the addresses, their bits, their arrays and their sockets.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::net_conversions::{IpInto, NetComparison, NetConversion};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::crossing::CrossingMethod;
use super::super::super::runtime::trait_records::TraitRecordMember;
use crate::decisions::IntegerHolding;

/// The runtime's function that makes an `IpAddr` by `into`.
const fn ip_into(into: IpInto) -> &'static str {
    match into {
        IpInto::Same => "fromIp",
        IpInto::V4 => "fromIpv4",
        IpInto::V6 => "fromIpv6",
        IpInto::Octets4 => "fromOctets4",
        IpInto::Octets16 => "fromOctets16",
        IpInto::Segments => "fromSegments",
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `IpAddr` compared with one version's address, or of that address compared
    /// with an `IpAddr`, where `trait_ref` names one.
    pub(crate) fn net_mixed_comparison(
        &self,
        member: TraitRecordMember,
        trait_ref: &TraitRef,
    ) -> Option<JsExpression<'a>> {
        let comparison = NetComparison::of(
            trait_ref.self_ty.peel_references(),
            trait_ref.arguments.first()?.peel_references(),
        )?;
        let (namespace, against) = match comparison {
            NetComparison::IpWithV4 => (RuntimeValue::IpAddr, "Ipv4"),
            NetComparison::IpWithV6 => (RuntimeValue::IpAddr, "Ipv6"),
            NetComparison::V4WithIp => (RuntimeValue::Ipv4Addr, "Ip"),
            NetComparison::V6WithIp => (RuntimeValue::Ipv6Addr, "Ip"),
        };
        let record = if member == TraitRecordMember::PartialEq {
            "PartialEq"
        } else if member == TraitRecordMember::PartialOrd {
            "PartialOrd"
        } else {
            return None;
        };
        Some(self.runtime_member(namespace, &format!("{record}{against}")))
    }

    /// `value` of type `from` as a `to`, where `core::net` has the conversion; `value` back
    /// otherwise.
    pub(crate) fn net_converted(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let Some(conversion) = NetConversion::of(from, to) else {
            return Err(value);
        };
        let call = |namespace: RuntimeValue, function: &str, operand: JsExpression<'a>| {
            self.js
                .call(self.runtime_member(namespace, function), [operand])
        };
        Ok(match conversion {
            NetConversion::Ip(into) => call(RuntimeValue::IpAddr, ip_into(into), value),
            NetConversion::V4FromBits => call(RuntimeValue::Ipv4Addr, "fromBits", value),
            NetConversion::V4ToBits => call(RuntimeValue::Ipv4Addr, "toBits", value),
            NetConversion::V4FromOctets => call(RuntimeValue::Ipv4Addr, "fromOctets", value),
            NetConversion::V6FromBits => {
                call(RuntimeValue::Ipv6Addr, "fromBits", self.runtime_u128(value))
            }
            NetConversion::V6ToBits => {
                self.program_u128(call(RuntimeValue::Ipv6Addr, "toBits", value))
            }
            NetConversion::V6FromOctets => call(RuntimeValue::Ipv6Addr, "fromOctets", value),
            NetConversion::V6FromSegments => call(RuntimeValue::Ipv6Addr, "fromSegments", value),
            NetConversion::SocketFromV4 => call(RuntimeValue::SocketAddr, "fromV4", value),
            NetConversion::SocketFromV6 => call(RuntimeValue::SocketAddr, "fromV6", value),
            NetConversion::SocketFromPair(into) => self.js.call(
                self.runtime_member(RuntimeValue::SocketAddr, "fromPair"),
                [
                    value,
                    self.runtime_member(RuntimeValue::IpAddr, ip_into(into)),
                ],
            ),
        })
    }

    /// A `u128` the program holds, as the runtime takes it.
    fn runtime_u128(&self, value: JsExpression<'a>) -> JsExpression<'a> {
        if self.program.integers != IntegerHolding::Number {
            return value;
        }
        self.js.call(
            self.runtime_member(
                RuntimeValue::IntegerCrossing,
                CrossingMethod::BigU128.as_str(),
            ),
            [value],
        )
    }

    /// A `u128` the runtime gave, as the program holds it.
    fn program_u128(&self, value: JsExpression<'a>) -> JsExpression<'a> {
        if self.program.integers != IntegerHolding::Number {
            return value;
        }
        self.js.call(
            self.runtime_member(
                RuntimeValue::IntegerCrossing,
                CrossingMethod::Rounded.as_str(),
            ),
            [value],
        )
    }
}
