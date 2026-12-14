//! JavaScript statement and declaration constructors.

use oxc_allocator::{ArenaBox, CloneIn, GetAllocator};
use oxc_ast::ast::{
    BindingIdentifier, BindingPattern, BlockStatement, CatchClause, CatchParameter, Declaration,
    ExportSpecifier, Expression, FormalParameter, FormalParameterKind, FormalParameters,
    FunctionBody, FunctionType, ImportDeclarationSpecifier, ImportOrExportKind, LabelIdentifier,
    ModuleExportName, Statement, StringLiteral, TSType, TSTypeAnnotation, TSTypeParameter,
    TSTypeParameterDeclaration, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

use super::{Function, Js, Param, TypeParam, Visibility};

impl<'a> Js<'a> {
    pub fn expr_stmt(&self, expression: Expression<'a>) -> Statement<'a> {
        Statement::new_expression_statement(SPAN, expression, self)
    }

    pub fn ret(&self, value: Option<Expression<'a>>) -> Statement<'a> {
        Statement::new_return_statement(SPAN, value, self)
    }

    pub fn block(&self, body: Vec<Statement<'a>>) -> Statement<'a> {
        Statement::new_block_statement(SPAN, self.vec(body), self)
    }

    pub fn if_stmt(
        &self,
        test: Expression<'a>,
        consequent: Vec<Statement<'a>>,
        alternate: Option<Vec<Statement<'a>>>,
    ) -> Statement<'a> {
        // TypeScript narrows nothing in code it finds unreachable, which then does not type-check:
        // the branch a literal never takes is left out.
        let alternate = match &test {
            Expression::BooleanLiteral(taken) if taken.value => None,
            Expression::BooleanLiteral(_) => return self.block(alternate.unwrap_or_default()),
            _ => alternate,
        };
        let alternate = alternate.map(|body| self.block_or_if(body));
        Statement::new_if_statement(SPAN, test, self.block(consequent), alternate, self)
    }

    /// An `else` body that is a single `if` stays an `else if`.
    fn block_or_if(&self, mut body: Vec<Statement<'a>>) -> Statement<'a> {
        if body.len() == 1
            && matches!(body.first(), Some(Statement::IfStatement(_)))
            && let Some(statement) = body.pop()
        {
            return statement;
        }
        self.block(body)
    }

    pub fn while_stmt(&self, test: Expression<'a>, body: Vec<Statement<'a>>) -> Statement<'a> {
        Statement::new_while_statement(SPAN, test, self.block(body), self)
    }

    /// `for (const element of iterable) body`.
    pub fn for_of(
        &self,
        element: &str,
        iterable: Expression<'a>,
        body: Vec<Statement<'a>>,
    ) -> Statement<'a> {
        let declarator = VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, self.ident_str(element), self),
            None,
            None,
            false,
            self,
        );
        let left = oxc_ast::ast::ForStatementLeft::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            self.vec([declarator]),
            false,
            self,
        );
        Statement::new_for_of_statement(SPAN, false, left, iterable, self.block(body), self)
    }

    /// `for (let name = init; test; update) body`.
    pub fn for_stmt(
        &self,
        name: &str,
        init: Expression<'a>,
        test: Expression<'a>,
        update: Expression<'a>,
        body: Vec<Statement<'a>>,
    ) -> Statement<'a> {
        let declarator = VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, self.ident_str(name), self),
            None,
            Some(init),
            false,
            self,
        );
        let init = oxc_ast::ast::ForStatementInit::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Let,
            self.vec([declarator]),
            false,
            self,
        );
        Statement::new_for_statement(
            SPAN,
            Some(init),
            Some(test),
            Some(update),
            self.block(body),
            self,
        )
    }

    /// `try { body } catch (param) { handler }`.
    pub fn try_catch(
        &self,
        body: Vec<Statement<'a>>,
        param: &str,
        handler: Vec<Statement<'a>>,
    ) -> Statement<'a> {
        Statement::new_try_statement(
            SPAN,
            BlockStatement::boxed(SPAN, self.vec(body), self),
            Some(self.catch_clause(param, handler)),
            None,
            self,
        )
    }

    /// `try { body } finally { finalizer }`.
    pub fn try_finally(
        &self,
        body: Vec<Statement<'a>>,
        finalizer: Vec<Statement<'a>>,
    ) -> Statement<'a> {
        Statement::new_try_statement(
            SPAN,
            BlockStatement::boxed(SPAN, self.vec(body), self),
            None,
            Some(BlockStatement::boxed(SPAN, self.vec(finalizer), self)),
            self,
        )
    }

    /// `try { body } catch (param) { handler } finally { finalizer }`.
    pub fn try_catch_finally(
        &self,
        body: Vec<Statement<'a>>,
        param: &str,
        handler: Vec<Statement<'a>>,
        finalizer: Vec<Statement<'a>>,
    ) -> Statement<'a> {
        Statement::new_try_statement(
            SPAN,
            BlockStatement::boxed(SPAN, self.vec(body), self),
            Some(self.catch_clause(param, handler)),
            Some(BlockStatement::boxed(SPAN, self.vec(finalizer), self)),
            self,
        )
    }

    fn catch_clause(
        &self,
        param: &str,
        handler: Vec<Statement<'a>>,
    ) -> ArenaBox<'a, CatchClause<'a>> {
        CatchClause::boxed(
            SPAN,
            Some(CatchParameter::new(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, self.ident_str(param), self),
                None,
                self,
            )),
            BlockStatement::boxed(SPAN, self.vec(handler), self),
            self,
        )
    }

    pub fn throw_stmt(&self, argument: Expression<'a>) -> Statement<'a> {
        Statement::new_throw_statement(SPAN, argument, self)
    }

    /// A copy of `statements`, for code that is written in two places.
    pub fn copy_statements(&self, statements: &[Statement<'a>]) -> Vec<Statement<'a>> {
        statements
            .iter()
            .map(|statement| statement.clone_in(self.allocator()))
            .collect()
    }

    pub fn labeled(&self, label: &str, body: Statement<'a>) -> Statement<'a> {
        Statement::new_labeled_statement(
            SPAN,
            LabelIdentifier::new(SPAN, self.ident_str(label), self),
            body,
            self,
        )
    }

    pub fn break_stmt(&self, label: Option<&str>) -> Statement<'a> {
        let label = label.map(|name| LabelIdentifier::new(SPAN, self.ident_str(name), self));
        Statement::new_break_statement(SPAN, label, self)
    }

    pub fn continue_stmt(&self, label: Option<&str>) -> Statement<'a> {
        let label = label.map(|name| LabelIdentifier::new(SPAN, self.ident_str(name), self));
        Statement::new_continue_statement(SPAN, label, self)
    }

    /// `let name: ty = init;` (`const` when `constant`).
    pub fn let_decl(
        &self,
        name: &str,
        ty: Option<TSType<'a>>,
        init: Option<Expression<'a>>,
        constant: bool,
    ) -> Statement<'a> {
        let kind = if constant {
            VariableDeclarationKind::Const
        } else {
            VariableDeclarationKind::Let
        };
        Statement::from(self.variable_declaration(kind, name, ty, init))
    }

    /// `var name: ty;`: a binding that exists, `undefined`, before any code of the module
    /// runs, so another module that reaches it during a cycle of imports finds it.
    pub fn var_decl(&self, name: &str, ty: TSType<'a>) -> Statement<'a> {
        Statement::from(self.variable_declaration(
            VariableDeclarationKind::Var,
            name,
            Some(ty),
            None,
        ))
    }

    fn variable_declaration(
        &self,
        kind: VariableDeclarationKind,
        name: &str,
        ty: Option<TSType<'a>>,
        init: Option<Expression<'a>>,
    ) -> Declaration<'a> {
        // A typed `let` without initializer is assigned on every path before use (branch results,
        // pattern bindings), which TypeScript's flow analysis cannot always see.
        let definite = ty.is_some() && init.is_none() && kind == VariableDeclarationKind::Let;
        let declarator = VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, self.ident_str(name), self),
            ty.map(|ty| TSTypeAnnotation::boxed(SPAN, ty, self)),
            init,
            definite,
            self,
        );
        Declaration::new_variable_declaration(SPAN, kind, self.vec([declarator]), false, self)
    }

    pub fn export_const(
        &self,
        name: &str,
        ty: Option<TSType<'a>>,
        init: Expression<'a>,
    ) -> Statement<'a> {
        let declaration =
            self.variable_declaration(VariableDeclarationKind::Const, name, ty, Some(init));
        Statement::new_export_declaration(SPAN, declaration, self)
    }

    pub fn function_decl(
        &self,
        name: &str,
        visibility: Visibility,
        function: Function<'a>,
    ) -> Statement<'a> {
        let declaration = Declaration::new_function_declaration(
            SPAN,
            FunctionType::FunctionDeclaration,
            Some(BindingIdentifier::new(SPAN, self.ident_str(name), self)),
            false,
            false,
            false,
            self.constrained_type_parameters(function.type_params),
            None,
            self.formal_parameters(function.params),
            Some(TSTypeAnnotation::boxed(SPAN, function.return_type, self)),
            Some(FunctionBody::boxed(SPAN, [], self.vec(function.body), self)),
            self,
        );
        match visibility {
            Visibility::Exported => Statement::new_export_declaration(SPAN, declaration, self),
            Visibility::Local => Statement::from(declaration),
        }
    }

    /// `function`'s signature as an overload of the declaration of `name` that follows it.
    pub fn function_overload(
        &self,
        name: &str,
        visibility: Visibility,
        function: Function<'a>,
    ) -> Statement<'a> {
        let declaration = Declaration::new_function_declaration(
            SPAN,
            FunctionType::TSDeclareFunction,
            Some(BindingIdentifier::new(SPAN, self.ident_str(name), self)),
            false,
            false,
            false,
            self.constrained_type_parameters(function.type_params),
            None,
            self.formal_parameters(function.params),
            Some(TSTypeAnnotation::boxed(SPAN, function.return_type, self)),
            None,
            self,
        );
        match visibility {
            Visibility::Exported => Statement::new_export_declaration(SPAN, declaration, self),
            Visibility::Local => Statement::from(declaration),
        }
    }

    pub fn type_alias(
        &self,
        name: &str,
        exported: bool,
        type_params: Vec<TypeParam<'a>>,
        ty: TSType<'a>,
    ) -> Statement<'a> {
        let declaration = Declaration::new_ts_type_alias_declaration(
            SPAN,
            BindingIdentifier::new(SPAN, self.ident_str(name), self),
            self.constrained_type_parameters(type_params),
            ty,
            false,
            self,
        );
        if exported {
            Statement::new_export_declaration(SPAN, declaration, self)
        } else {
            Statement::from(declaration)
        }
    }

    /// `import { a, b as c } from "source";` (type-only when `type_only`).
    /// `import "<source>";`, which runs the module and binds nothing of it.
    pub fn import_for_effect(&self, source: &str) -> Statement<'a> {
        Statement::new_import_declaration(
            SPAN,
            None,
            StringLiteral::new(SPAN, self.str(source), None, self),
            None,
            None,
            ImportOrExportKind::Value,
            self,
        )
    }

    pub fn import(
        &self,
        names: &[(String, String)],
        source: &str,
        type_only: bool,
    ) -> Statement<'a> {
        let kind = if type_only {
            ImportOrExportKind::Type
        } else {
            ImportOrExportKind::Value
        };
        let specifiers = self.vec(names.iter().map(|(imported, local)| {
            ImportDeclarationSpecifier::new_import_specifier(
                SPAN,
                ModuleExportName::new_identifier_name(SPAN, self.ident_str(imported), self),
                BindingIdentifier::new(SPAN, self.ident_str(local), self),
                ImportOrExportKind::Value,
                self,
            )
        }));
        Statement::new_import_declaration(
            SPAN,
            Some(specifiers),
            StringLiteral::new(SPAN, self.str(source), None, self),
            None,
            None,
            kind,
            self,
        )
    }

    /// `export { a, b as c } from "source";` (type-only when `type_only`).
    pub fn export_from(
        &self,
        names: &[(String, String)],
        source: &str,
        type_only: bool,
    ) -> Statement<'a> {
        let specifiers = self.vec(names.iter().map(|(declared, exported)| {
            ExportSpecifier::new(
                SPAN,
                ModuleExportName::new_identifier_name(SPAN, self.ident_str(declared), self),
                ModuleExportName::new_identifier_name(SPAN, self.ident_str(exported), self),
                ImportOrExportKind::Value,
                self,
            )
        }));
        Statement::new_export_from_declaration(
            SPAN,
            specifiers,
            StringLiteral::new(SPAN, self.str(source), None, self),
            if type_only {
                ImportOrExportKind::Type
            } else {
                ImportOrExportKind::Value
            },
            None,
            self,
        )
    }

    /// `export * from "source";`.
    pub fn export_everything(&self, source: &str) -> Statement<'a> {
        Statement::new_export_all_declaration(
            SPAN,
            None,
            StringLiteral::new(SPAN, self.str(source), None, self),
            None,
            ImportOrExportKind::Value,
            self,
        )
    }

    pub(super) fn formal_parameters(
        &self,
        params: Vec<Param<'a>>,
    ) -> ArenaBox<'a, FormalParameters<'a>> {
        let items = self.vec(params.into_iter().map(|param| {
            FormalParameter::new(
                SPAN,
                [],
                BindingPattern::new_binding_identifier(SPAN, self.ident_str(&param.name), self),
                param.ty.map(|ty| TSTypeAnnotation::boxed(SPAN, ty, self)),
                None,
                param.optional,
                None,
                false,
                false,
                self,
            )
        }));
        FormalParameters::boxed(
            SPAN,
            FormalParameterKind::FormalParameter,
            items,
            None,
            self,
        )
    }

    pub(super) fn type_parameters(
        &self,
        names: &[String],
    ) -> Option<ArenaBox<'a, TSTypeParameterDeclaration<'a>>> {
        self.constrained_type_parameters(TypeParam::unconstrained(names))
    }

    pub(super) fn constrained_type_parameters(
        &self,
        params: Vec<TypeParam<'a>>,
    ) -> Option<ArenaBox<'a, TSTypeParameterDeclaration<'a>>> {
        if params.is_empty() {
            return None;
        }
        let params = self.vec(params.into_iter().map(|param| {
            TSTypeParameter::new(
                SPAN,
                BindingIdentifier::new(SPAN, self.ident_str(&param.name), self),
                param.constraint,
                param.default,
                false,
                false,
                false,
                self,
            )
        }));
        Some(TSTypeParameterDeclaration::boxed(SPAN, params, self))
    }
}
