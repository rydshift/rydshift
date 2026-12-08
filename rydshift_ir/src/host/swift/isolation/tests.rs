use std::collections::BTreeSet;

use super::{Held, Node, NodeKind, holds, settle};
use crate::host::HostType;
use crate::host::swift::availability::Availability;
use crate::host::swift::{Isolation, SwiftHostType, SwiftPath};
use crate::std_item::StdType;
use crate::symbol::{CrateKey, SymbolId};
use crate::types::{Ty, Type, Tys};

fn symbol(index: usize) -> SymbolId {
    SymbolId {
        krate: CrateKey(1),
        index,
    }
}

fn host(host: SwiftHostType) -> Type {
    Type::Host(Box::new(HostType::Swift(host)))
}

fn class(isolation: Isolation) -> Type {
    host(SwiftHostType::Class {
        path: SwiftPath {
            module: "AppKit".to_owned(),
            names: vec!["NSWindow".to_owned()],
        },
        isolation,
        availability: Availability::ALWAYS,
    })
}

fn node<'ir>(index: usize, kind: NodeKind<'ir>, itself: bool, named: &[usize]) -> Node<'ir> {
    Node {
        symbol: symbol(index),
        kind,
        itself,
        named: named.iter().copied().map(symbol).collect(),
        asked: BTreeSet::new(),
    }
}

fn function(index: usize, itself: bool, named: &[usize]) -> Node<'static> {
    node(
        index,
        NodeKind::Function { conformance: None },
        itself,
        named,
    )
}

fn method(index: usize, itself: bool, conformance: usize) -> Node<'static> {
    node(
        index,
        NodeKind::Function {
            conformance: Some(symbol(conformance)),
        },
        itself,
        &[],
    )
}

#[test]
fn a_value_is_bound_where_it_or_what_it_holds_is_the_main_threads() {
    let none = BTreeSet::new();
    let proof = host(SwiftHostType::MainThread);
    assert!(holds(&proof, Held::Bound, &none));
    assert!(holds(
        &Type::Std(StdType::Option, Tys::new(vec![proof.clone()])),
        Held::Bound,
        &none
    ));
    assert!(holds(
        &Type::Reference {
            mutable: false,
            pointee: Ty::new(class(Isolation::MainActor)),
        },
        Held::Bound,
        &none
    ));
    assert!(!holds(&class(Isolation::Nonisolated), Held::Bound, &none));
    assert!(!holds(&host(SwiftHostType::Platform), Held::Bound, &none));
    let wrapper = Type::Adt(symbol(3), Tys::new(vec![Type::Bool]), Box::default());
    assert!(!holds(&wrapper, Held::Bound, &none));
    assert!(holds(&wrapper, Held::Bound, &BTreeSet::from([symbol(3)])));
}

#[test]
fn glue_is_what_a_value_owns_and_not_what_it_borrows() {
    let glued = BTreeSet::from([symbol(5)]);
    let guard = Type::Adt(symbol(5), Tys::new(Vec::new()), Box::default());
    assert!(holds(
        &Type::Std(StdType::Vec, Tys::new(vec![guard.clone()])),
        Held::Glue,
        &glued
    ));
    assert!(!holds(
        &Type::Reference {
            mutable: true,
            pointee: Ty::new(guard),
        },
        Held::Glue,
        &glued
    ));
    assert!(!holds(&host(SwiftHostType::MainThread), Held::Glue, &glued));
}

#[test]
fn whatever_calls_code_of_the_main_actor_runs_there_and_nothing_else_does() {
    let nodes = [
        function(1, true, &[]),
        function(2, false, &[1]),
        function(3, false, &[2]),
        function(4, false, &[]),
    ];
    let main = settle(&nodes, BTreeSet::new());
    assert!(main.runs_on_main(symbol(1)));
    assert!(main.runs_on_main(symbol(3)));
    assert!(!main.runs_on_main(symbol(4)));
}

#[test]
fn a_witness_conforms_on_the_main_actor_where_one_of_its_methods_runs_there() {
    let nodes = [
        method(10, true, 12),
        method(11, false, 12),
        node(
            12,
            NodeKind::Conformance {
                methods: vec![symbol(10), symbol(11)],
            },
            false,
            &[],
        ),
        // What uses the conformance, through a proof that selects it.
        function(13, false, &[12]),
    ];
    let main = settle(&nodes, BTreeSet::new());
    assert!(main.conforms_on_main(symbol(12)));
    assert!(main.runs_on_main(symbol(11)));
    assert!(main.runs_on_main(symbol(13)));
}

#[test]
fn generic_code_runs_where_a_requirement_it_asks_does() {
    let asking = |index: usize, asked: usize| Node {
        asked: BTreeSet::from([symbol(asked)]),
        ..function(index, false, &[])
    };
    let nodes = [
        function(30, true, &[]),
        function(31, false, &[]),
        node(32, NodeKind::Requirement, false, &[30]),
        node(33, NodeKind::Requirement, false, &[31]),
        asking(34, 32),
        asking(35, 33),
    ];
    let main = settle(&nodes, BTreeSet::new());
    assert!(main.requires_main(symbol(32)));
    assert!(!main.requires_main(symbol(33)));
    assert!(main.runs_on_main(symbol(34)));
    assert!(!main.runs_on_main(symbol(35)));
}

#[test]
fn glue_runs_where_its_destructor_does_and_a_static_made_there_is_known() {
    let guard = Type::Adt(symbol(20), Tys::new(Vec::new()), Box::default());
    let boxed = Type::Std(StdType::Box, Tys::new(vec![guard]));
    let nodes = [
        function(21, true, &[]),
        node(
            20,
            NodeKind::Glued {
                destructor: Some(symbol(21)),
                fields: Vec::new(),
            },
            false,
            &[],
        ),
        node(
            22,
            NodeKind::Glued {
                destructor: None,
                fields: vec![&boxed],
            },
            false,
            &[],
        ),
        // A static that only holds a value whose glue is the main actor's is made anywhere.
        node(23, NodeKind::Made, false, &[20]),
        node(24, NodeKind::Made, false, &[21]),
    ];
    let main = settle(&nodes, BTreeSet::new());
    assert!(main.drops_on_main(symbol(20)));
    assert!(main.drops_on_main(symbol(22)));
    assert!(!main.made_on_main(symbol(23)));
    assert!(main.made_on_main(symbol(24)));
}
