use super::HeldItems;
use crate::Module;
use crate::body::{Body, Local, LocalInitialization, LocalUsage};
use crate::generics::Generics;
use crate::item::{CallerKind, Code, Function, FunctionKind, Item};
use crate::link::{BodyWriter, restore_bodies};
use crate::reach::reach_units;
use crate::reexport::Reexports;
use crate::symbol::{CrateKey, ModuleId, SpanId, SymbolId};
use crate::types::{Type, Tys};

const KEY: CrateKey = CrateKey(11);

fn symbol(index: usize) -> SymbolId {
    SymbolId { krate: KEY, index }
}

fn span() -> SpanId {
    SpanId {
        krate: KEY,
        index: 1,
    }
}

/// A function whose body holds a local of the struct `symbol(9)`, which only its body names.
fn item() -> Item {
    let mut body = Body::empty(span());
    body.locals.push(Local {
        name: "held".to_string(),
        ty: Type::Adt(symbol(9), Tys::empty(), Box::default()),
        mutable: false,
        span: span(),
        usage: LocalUsage {
            initialization: LocalInitialization::Initialized,
            moves: Vec::new(),
            capture: None,
            storage: None,
        },
        extended: None,
    });
    Item::Function(Function {
        symbol: symbol(3),
        kind: FunctionKind::Function,
        caller: CallerKind::Own,
        requirement: None,
        lending: Vec::new(),
        generics: Generics::default(),
        output: Type::Unit,
        code: Code::Body {
            params: Vec::new(),
            body: Box::new(body),
        },
        reachable: true,
        declared: None,
    })
}

fn directory(name: &str) -> Result<std::path::PathBuf, String> {
    let directory =
        std::env::temp_dir().join(format!("rydshift-held-items-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    Ok(directory)
}

fn uses(item: &Item, held: &HeldItems) -> Vec<SymbolId> {
    held.units_of(item)
        .into_iter()
        .flat_map(|unit| unit.uses)
        .collect()
}

#[test]
fn a_held_item_keeps_what_its_body_named_and_gets_its_body_back() -> Result<(), String> {
    let directory = directory("restore")?;
    let mut writer = BodyWriter::create(&directory, KEY)?;
    let mut held = HeldItems::default();
    let mut item = item();
    held.hold(&mut item, &mut |body| writer.write(body))?;
    writer.finish()?;
    let Item::Function(function) = &item else {
        return Err("the item is no longer a function".to_string());
    };
    assert!(
        matches!(function.code, Code::Declared { held: Some(0), .. }),
        "{:?}",
        function.code
    );
    // Its declaration no longer names the struct; what was kept of its body does.
    assert!(
        !reach_units(&item)
            .into_iter()
            .any(|unit| unit.uses.contains(&symbol(9)))
    );
    assert!(uses(&item, &held).contains(&symbol(9)));
    assert!(held.facts(symbol(3)).is_some());
    let mut modules = vec![Module {
        id: ModuleId {
            krate: KEY,
            index: 0,
        },
        path: Vec::new(),
        items: vec![item],
        computed: Vec::new(),
        reexports: Reexports::default(),
    }];
    let restored = restore_bodies(&directory, KEY, &mut modules);
    std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
    restored?;
    let restored = modules
        .first()
        .and_then(|module| module.items.first())
        .ok_or("the module lost its item")?;
    let Item::Function(function) = restored else {
        return Err("the item is no longer a function".to_string());
    };
    let Code::Body { body, .. } = &function.code else {
        return Err(format!("the body was not read back: {:?}", function.code));
    };
    assert_eq!(body.locals.len(), 1);
    Ok(())
}

#[test]
fn an_item_whose_body_cannot_be_written_keeps_it() -> Result<(), String> {
    let mut held = HeldItems::default();
    let mut item = item();
    let written = held.hold(&mut item, &mut |_| Err("the disk is full".to_string()));
    assert_eq!(written, Err("the disk is full".to_string()));
    let Item::Function(function) = &item else {
        return Err("the item is no longer a function".to_string());
    };
    assert!(matches!(function.code, Code::Body { .. }));
    Ok(())
}

#[test]
fn a_unit_the_item_no_longer_declares_is_left_out() -> Result<(), String> {
    let mut held = HeldItems::default();
    let mut item = item();
    held.hold(&mut item, &mut |_| Ok(0))?;
    // An item of another symbol was never held, and its units are what its declaration gives.
    let other = Item::Function(match item {
        Item::Function(function) => Function {
            symbol: symbol(4),
            ..function
        },
        Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Impl(_) | Item::Trait(_) => {
            return Err("the item is no longer a function".to_string());
        }
    });
    assert!(!uses(&other, &held).contains(&symbol(9)));
    Ok(())
}
