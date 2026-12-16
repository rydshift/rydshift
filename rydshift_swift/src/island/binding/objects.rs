//! A trait object in an allocation the program shares with its crate's island, an `Rc<dyn Trait>`
//! or an `Arc<dyn Trait>` (`IslandObjects.swift`). Each trait object has three functions the
//! driver writes: one makes the object of the island value the program holds an object of the
//! island's as; an island function generic over the object is generated as what makes the holder
//! of the program's objects, which the island holds proxies of; and one calls it at the object.

use rydshift_ir::body::Body;
use rydshift_ir::expression::ExpressionKind;
use rydshift_ir::island::home::{Island, Proxied, SharedObject};
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::body::scope::MachineScope;
use crate::island::wire::codecs;
use crate::items::Member;
use crate::runtime::island::Codec;
use crate::runtime::thrown::panics;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Statement,
};

impl<'ir> SwiftCodegen<'ir> {
    /// Whether `function` is the island function that makes the holder of a trait object's
    /// objects of the program's.
    pub(crate) fn makes_object_holder(&self, function: &Function) -> bool {
        self.context
            .krate
            .island_objects
            .iter()
            .any(|object| object.registers == function.symbol)
    }

    /// The trait object whose holder `function` gives, where it is the program's function that
    /// calls the island function at the object.
    pub(crate) fn holds_object(&self, function: &Function) -> Option<SharedObject> {
        self.context
            .krate
            .island_objects
            .iter()
            .find(|object| object.holds == function.symbol)
            .copied()
    }

    /// The function of the crate's `symbol` by its path, as a value.
    fn function_path(&self, symbol: SymbolId, span: SpanId) -> Option<Expression> {
        let Some(path) = self.context.index.path(self.context.krate, symbol) else {
            self.error(span, "rydshift: a function with no path to it".to_owned());
            return None;
        };
        Expression::qualified(&path)
    }

    /// The codec of the trait object `ty` an `Rc` or an `Arc` that crosses to the island holds.
    pub(crate) fn shared_object_codec(&self, ty: &Type, span: SpanId) -> Option<Expression> {
        let found = self.context.krate.island_objects.iter().find_map(|object| {
            let (_, shares) = self.context.index.function(object.shares)?;
            let boxed_object = matches!(&shares.output, Type::Std(StdType::Box, arguments)
                if arguments.first() == Some(ty));
            if !boxed_object {
                return None;
            }
            let stand_in = match shares.parameter_type(0)?.into_owned() {
                Type::Std(StdType::Box, arguments) => arguments.into_iter().next()?,
                _ => return None,
            };
            Some((*object, stand_in))
        });
        let Some((SharedObject { shares, holds, .. }, stand_in)) = found else {
            return self.uncrossed(span, "a trait object the driver wrote no functions for");
        };
        let key = self
            .context
            .krate
            .symbols
            .get(holds)
            .map(|symbol| symbol.name.clone())?;
        self.import_island()?;
        let labelled = |label: &str, value: Expression| Argument {
            label: Some(label.to_owned()),
            value,
        };
        Some(codecs(Codec::Object).call_with(vec![
            Argument::unlabelled(self.island_entries()),
            Argument::unlabelled(Expression::Literal(Literal::String(key))),
            labelled("shares", self.function_path(shares, span)?),
            labelled("holder", self.function_path(holds, span)?),
            labelled("standIn", self.island_codec(&stand_in, span)?),
        ]))
    }

    /// The function generated for `function`, a member of `member`, which makes a holder of the
    /// program's objects of the type its one slot is, and calls nothing: the island reaches each
    /// by its entry in it. It is generic over the object, as the island function is.
    pub(crate) fn object_holder_binding(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
        island: &'ir Island,
        (body, proxied): (&'ir Body, &'ir Proxied),
    ) -> Option<Declaration> {
        let (place, rust_name) = self.bound_name(function)?;
        self.import_island()?;
        let (mut signature, mut lowering) =
            self.member_signature(function, member, rust_name, place, body)?;
        let (mut params, _) = self.binding_params(function, island, &mut lowering, place)?;
        self.trailing_params(function, member, &mut signature, &mut params);
        lowering.set_machine_scope(MachineScope {
            generics: signature.witnesses.generics.clone(),
            requirements: signature.witnesses.requirements.clone(),
            inputs: params.clone(),
            conforming: None,
        });
        let (proxies, mut statements) = self.made_proxies(&mut lowering, proxied, place)?;
        let (Some(slot), Some(holder)) = (proxied.slots.first(), proxies.holders.first()) else {
            self.error(
                place,
                "rydshift: the island function of a shared trait object has no slot; this is a bug in rydshift".to_owned(),
            );
            return None;
        };
        statements.push(Statement::Return(Some(Expression::name(holder))));
        Some(Declaration::Function(SwiftFunction {
            name: signature.name,
            is_static: true,
            generics: signature.witnesses.generics,
            params,
            throws: Some(panics()),
            output: Runtime::Island(IslandType::ProxySlot)
                .ty(vec![self.swift_type(slot, Some(place))?]),
            requirements: signature.witnesses.requirements,
            body: Some(statements),
        }))
    }

    /// The function generated for `function`, of `body`, the program's that calls the island
    /// function of `object` at the trait object: the holder that call makes, which the object's
    /// codec makes the holder of the program's objects of it with.
    pub(crate) fn object_holds_binding(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
        object: SharedObject,
        body: &'ir Body,
    ) -> Option<Declaration> {
        let (place, rust_name) = self.bound_name(function)?;
        let Some((call, trait_object)) = object.holder_call(body) else {
            self.error(
                place,
                "rydshift: the function that holds a shared trait object's objects does not call its island function; this is a bug in rydshift".to_owned(),
            );
            return None;
        };
        let ExpressionKind::Call {
            call: called,
            arguments,
        } = &call.kind
        else {
            return None;
        };
        let (signature, mut lowering) =
            self.member_signature(function, member, rust_name, place, body)?;
        let mut statements = Vec::new();
        let holder = lowering.call(called, arguments, call, &mut statements)?;
        statements.push(Statement::Return(Some(holder)));
        Some(Declaration::Function(SwiftFunction {
            name: signature.name,
            is_static: true,
            generics: Vec::new(),
            params: Vec::new(),
            throws: Some(panics()),
            output: Runtime::Island(IslandType::ProxySlot)
                .ty(vec![self.swift_type(trait_object, Some(place))?]),
            requirements: Vec::new(),
            body: Some(statements),
        }))
    }
}
