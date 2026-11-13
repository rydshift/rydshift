//! A module's program: its imports, what it tells the runtime first, then its body.

use oxc_ast::ast::{Program, SourceType, Statement};
use oxc_span::SPAN;
use rydshift_ir::CrateKind;

use super::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn generate_module(&self) -> Program<'a> {
        let mut body: Vec<Statement<'a>> = self.generate_items().into_iter().flatten().collect();
        // What a worker's message can name is registered before anything of the module runs.
        body.extend(self.value_registrations());
        body.append(&mut self.object_registrations.take());
        if let CrateKind::Binary { entry: Some(entry) } = &self.krate.kind {
            body.extend(self.entry_statement(entry));
        }
        let mut glue = self.recursive_statements.take();
        glue.append(&mut self.locations.take().statements);
        glue.append(&mut self.drop_glue_statements.take());
        glue.append(&mut body);
        body = glue;
        let prologue = self.prologue();
        // Imports are known only once the body has named everything it uses.
        let mut statements = self.import_statements();
        statements.extend(prologue);
        statements.append(&mut body);
        Program::new(
            SPAN,
            SourceType::ts(),
            "",
            [],
            None,
            [],
            self.js.vec(statements),
            &self.js,
        )
    }
}
