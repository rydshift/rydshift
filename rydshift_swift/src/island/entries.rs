//! The support entries of the island a crate calls into, made once, the first time an island call
//! reads them: before it makes them, the crate registers how to make the error object of each
//! payload of an `io::Error` the island may give back as its value.

use rydshift_ir::body::Body;
use rydshift_ir::island::home::IslandHome;

use super::binding::ISLAND_ENTRIES;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{Declaration, Expression, Statement};

impl SwiftCodegen<'_> {
    /// The static of the crate's root namespace that holds its island's entries, where it calls
    /// into an island.
    pub(crate) fn island_entries_declaration(&self) -> Option<Declaration> {
        if matches!(self.context.krate.island, IslandHome::None) {
            return None;
        }
        self.import_island()?;
        let mut body = Vec::new();
        for payload in &self.context.krate.island_payloads {
            let empty = Body::empty(payload.span);
            let mut lowering = Lowering::new(self, &empty, payload.symbol);
            body.push(Statement::Expression(
                lowering.payload_registration(payload)?,
            ));
        }
        body.push(Statement::Return(Some(self.island_entries_made())));
        let ty = Runtime::Island(IslandType::Entries).ty(Vec::new());
        Some(Declaration::Static {
            name: ISLAND_ENTRIES.to_owned(),
            ty: ty.clone(),
            value: Expression::Closure {
                params: Vec::new(),
                throws: None,
                output: ty,
                body,
            }
            .call(Vec::new()),
        })
    }
}
