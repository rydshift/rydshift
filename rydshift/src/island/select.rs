//! Selection: which items a back end cannot translate, given what it expresses.

use std::collections::BTreeSet;

use super::classification::{Classification, Owner};
use crate::codegen::traits::{Capabilities, IslandSupport};
use crate::ir::need::Need;
use crate::ir::symbol::{ModuleId, SpanId, SymbolId};

/// Something in the crate the back end can neither express nor set aside.
#[derive(PartialEq, Eq, Debug)]
pub struct Rejection {
    pub span: SpanId,
    /// The module that is left out of the crate for it.
    pub module: ModuleId,
    pub message: String,
    pub help: Option<String>,
    /// What else there is to know: how many more places have the same need.
    pub note: Option<String>,
}

#[derive(Default, PartialEq, Eq, Debug)]
pub struct Selection {
    /// The items that are not translated: something in each has no form in the output
    /// language.
    pub set_aside: BTreeSet<SymbolId>,
    pub rejections: Vec<Rejection>,
}

fn rejection(need: Need, capabilities: &Capabilities) -> (String, Option<String>) {
    match &capabilities.islands {
        IslandSupport::OptIn(hint) => ((hint.error)(need), Some(hint.help.to_owned())),
        IslandSupport::Enabled(_) => (
            format!(
                "rydshift: {} need an island, which is not implemented",
                need.plural()
            ),
            None,
        ),
    }
}

/// That `others` more places in `owner` have a need already reported there once.
fn unshown(others: usize, owner: Owner) -> Option<String> {
    let place = match owner {
        Owner::Item(_) => "item",
        Owner::Module(_) => "module",
    };
    match others {
        0 => None,
        1 => Some(format!("1 more use in this {place} is not shown")),
        _ => Some(format!("{others} more uses in this {place} are not shown")),
    }
}

/// An item is set aside for any need the back end does not express, and so is every item
/// whose body it is written in: nothing outside that body can name it, so it is the item
/// around it that stands for it. Each such need is reported once for the item, where it first
/// appears: every further place asks for the same remedy, and one expression of a type is
/// rarely the only one.
pub fn select(classification: &Classification, capabilities: &Capabilities) -> Selection {
    let mut selection = Selection::default();
    for item in &classification.needs {
        let unexpressed: Vec<_> = item
            .sites
            .iter()
            .filter(|site| !capabilities.expresses.contains(&site.need))
            .collect();
        if unexpressed.is_empty() {
            continue;
        }
        if let Owner::Item(symbol) = item.owner {
            selection.set_aside.insert(symbol);
        }
        let mut reported: Vec<Need> = Vec::new();
        for site in &unexpressed {
            if reported.contains(&site.need) {
                continue;
            }
            reported.push(site.need);
            let others = unexpressed
                .iter()
                .filter(|other| other.need == site.need)
                .count()
                .saturating_sub(1);
            let (message, help) = rejection(site.need, capabilities);
            selection.rejections.push(Rejection {
                span: site.span,
                module: item.module,
                message,
                help,
                note: unshown(others, item.owner),
            });
        }
    }
    let mut promoted: Vec<SymbolId> = selection.set_aside.iter().copied().collect();
    while let Some(inner) = promoted.pop() {
        if let Some(outer) = classification.enclosing.get(&inner)
            && selection.set_aside.insert(*outer)
        {
            promoted.push(*outer);
        }
    }
    selection
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::{Rejection, select};
    use crate::codegen::traits::{Capabilities, IslandSupport, OptInHint};
    use crate::ir::need::{Need, NeedSite};
    use crate::ir::symbol::{ModuleId, SpanId, SymbolId};
    use crate::island::classification::{Classification, ItemNeeds, Owner};

    fn site(need: Need, span: usize) -> NeedSite {
        NeedSite {
            need,
            span: SpanId(span),
        }
    }

    fn item(symbol: usize, module: usize, sites: Vec<NeedSite>) -> ItemNeeds {
        ItemNeeds {
            owner: Owner::Item(SymbolId(symbol)),
            module: ModuleId(module),
            sites,
        }
    }

    fn classification() -> Classification {
        Classification {
            needs: vec![
                item(
                    3,
                    1,
                    vec![site(Need::RawPointer, 7), site(Need::Transmute, 8)],
                ),
                ItemNeeds {
                    owner: Owner::Module(ModuleId(2)),
                    module: ModuleId(2),
                    sites: vec![site(Need::ForeignItem, 9)],
                },
            ],
            enclosing: BTreeMap::new(),
        }
    }

    fn opt_in(expresses: &[Need]) -> Capabilities {
        Capabilities {
            expresses: expresses.iter().copied().collect(),
            islands: IslandSupport::OptIn(OptInHint {
                error: |need| format!("no {} without the opt-in", need.plural()),
                help: "opt in",
            }),
        }
    }

    fn rejected(span: usize, module: usize, message: &str, note: Option<&str>) -> Rejection {
        Rejection {
            span: SpanId(span),
            module: ModuleId(module),
            message: message.to_owned(),
            help: Some("opt in".to_owned()),
            note: note.map(str::to_owned),
        }
    }

    fn symbols(ids: &[usize]) -> BTreeSet<SymbolId> {
        ids.iter().copied().map(SymbolId).collect()
    }

    #[test]
    fn an_item_with_an_unexpressed_need_is_set_aside_and_each_need_rejected() {
        let selection = select(&classification(), &opt_in(&[]));
        assert_eq!(selection.set_aside, symbols(&[3]));
        assert_eq!(
            selection.rejections,
            vec![
                rejected(7, 1, "no raw pointers without the opt-in", None),
                rejected(8, 1, "no `transmute` calls without the opt-in", None),
                rejected(9, 2, "no foreign items without the opt-in", None),
            ]
        );
    }

    #[test]
    fn what_the_back_end_expresses_is_left_to_it() {
        let selection = select(
            &classification(),
            &opt_in(&[Need::RawPointer, Need::Transmute, Need::ForeignItem]),
        );
        assert!(selection.set_aside.is_empty());
        assert!(selection.rejections.is_empty());
        let partly = select(&classification(), &opt_in(&[Need::RawPointer]));
        assert_eq!(partly.set_aside, symbols(&[3]));
        assert_eq!(partly.rejections.len(), 2);
    }

    #[test]
    fn a_need_is_reported_once_where_it_first_appears_with_a_count_of_the_rest() {
        let repeated = Classification {
            needs: vec![
                item(
                    4,
                    1,
                    vec![
                        site(Need::RawPointer, 10),
                        site(Need::Transmute, 11),
                        site(Need::RawPointer, 12),
                        site(Need::RawPointer, 13),
                    ],
                ),
                ItemNeeds {
                    owner: Owner::Module(ModuleId(5)),
                    module: ModuleId(5),
                    sites: vec![site(Need::ForeignItem, 20), site(Need::ForeignItem, 21)],
                },
            ],
            enclosing: BTreeMap::new(),
        };
        assert_eq!(
            select(&repeated, &opt_in(&[])).rejections,
            vec![
                rejected(
                    10,
                    1,
                    "no raw pointers without the opt-in",
                    Some("2 more uses in this item are not shown")
                ),
                rejected(11, 1, "no `transmute` calls without the opt-in", None),
                rejected(
                    20,
                    5,
                    "no foreign items without the opt-in",
                    Some("1 more use in this module is not shown")
                ),
            ]
        );
        // What the back end expresses is neither reported nor counted among the rest.
        assert_eq!(
            select(&repeated, &opt_in(&[Need::RawPointer])).rejections,
            vec![
                rejected(11, 1, "no `transmute` calls without the opt-in", None),
                rejected(
                    20,
                    5,
                    "no foreign items without the opt-in",
                    Some("1 more use in this module is not shown")
                ),
            ]
        );
    }

    /// `1` is written in `2`, which is written in `3`; `7` is written in `8`. Only `1` has a
    /// need, and `9` stands alone with one.
    fn nested() -> Classification {
        Classification {
            needs: vec![
                item(1, 1, vec![site(Need::LayoutQuery, 30)]),
                item(9, 1, vec![site(Need::RawPointer, 31)]),
            ],
            enclosing: BTreeMap::from([
                (SymbolId(1), SymbolId(2)),
                (SymbolId(2), SymbolId(3)),
                (SymbolId(7), SymbolId(8)),
            ]),
        }
    }

    #[test]
    fn a_need_in_a_nested_item_sets_aside_every_item_around_it() {
        let selection = select(&nested(), &opt_in(&[]));
        // `1` for its own need, then `2` and `3` around it. `7` and `8` need nothing, and
        // being nested alone sets nothing aside.
        assert_eq!(selection.set_aside, symbols(&[1, 2, 3, 9]));
        // The items around it are not reported again: the need is where it is.
        assert_eq!(
            selection.rejections,
            vec![
                rejected(30, 1, "no memory layout queries without the opt-in", None),
                rejected(31, 1, "no raw pointers without the opt-in", None),
            ]
        );
    }

    #[test]
    fn a_need_the_back_end_expresses_sets_aside_nothing_around_it() {
        let selection = select(&nested(), &opt_in(&[Need::LayoutQuery]));
        assert_eq!(selection.set_aside, symbols(&[9]));
    }
}
