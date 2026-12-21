import SwiftParser
import SwiftSyntax

/// What settling changes in one file: each node, by what the compiler said at it.
final class Settler: SyntaxRewriter {
    private let settled: [SyntaxIdentifier: Settling]

    init(_ settled: [SyntaxIdentifier: Settling]) {
        self.settled = settled
        super.init()
    }

    override func visit(_ node: TryExprSyntax) -> ExprSyntax {
        let settling = settled[node.id]
        let visited = super.visit(node)
        guard let tried = visited.as(TryExprSyntax.self) else {
            return visited
        }
        switch settling {
        case .untried:
            return tried.expression.with(\.leadingTrivia, tried.leadingTrivia)
        case .forced:
            return forced(tried)
        case .uncaught, .unthrown, .closureUntried, .macroUntried, .macroRetried,
            .macroClosuresUntried, .undiscarded, .unread, nil:
            return visited
        }
    }

    override func visit(_ node: MacroExpansionExprSyntax) -> ExprSyntax {
        let settling = settled[node.id]
        let visited = super.visit(node)
        guard let expansion = visited.as(MacroExpansionExprSyntax.self) else {
            return visited
        }
        switch settling {
        case .macroUntried:
            return ExprSyntax(
                expansion.with(
                    \.arguments,
                    OwnThrows().rewrite(expansion.arguments).cast(LabeledExprListSyntax.self)))
        case .macroRetried:
            return ExprSyntax(retried(expansion))
        case .macroClosuresUntried:
            let untried = ClosuresUntried().rewrite(retried(expansion).arguments)
            return ExprSyntax(expansion.with(\.arguments, untried.cast(LabeledExprListSyntax.self)))
        case .untried, .uncaught, .unthrown, .forced, .closureUntried, .undiscarded, .unread, nil:
            return visited
        }
    }

    /// `expansion` with its first argument tried whole, where it is not already.
    private func retried(_ expansion: MacroExpansionExprSyntax) -> MacroExpansionExprSyntax {
        guard let first = expansion.arguments.first, !first.expression.is(TryExprSyntax.self) else {
            return expansion
        }
        let tried = TryExprSyntax(
            tryKeyword: .keyword(.try, trailingTrivia: .space),
            expression: first.expression.with(\.leadingTrivia, []))
            .with(\.leadingTrivia, first.expression.leadingTrivia)
        var arguments = Array(expansion.arguments)
        arguments[0] = first.with(\.expression, ExprSyntax(tried))
        return expansion.with(\.arguments, LabeledExprListSyntax(arguments))
    }

    override func visit(_ node: SequenceExprSyntax) -> ExprSyntax {
        let settling = settled[node.id]
        let visited = super.visit(node)
        guard settling == .undiscarded, let sequence = visited.as(SequenceExprSyntax.self),
            let discarded = sequence.elements.last
        else {
            return visited
        }
        return discarded.with(\.leadingTrivia, sequence.leadingTrivia)
            .with(\.trailingTrivia, sequence.trailingTrivia)
    }

    override func visit(_ node: IdentifierPatternSyntax) -> PatternSyntax {
        guard settled[node.id] == .unread else {
            return super.visit(node)
        }
        return PatternSyntax(
            WildcardPatternSyntax(
                wildcard: .wildcardToken(
                    leadingTrivia: node.leadingTrivia, trailingTrivia: node.trailingTrivia)))
    }

    override func visit(_ node: ClosureExprSyntax) -> ExprSyntax {
        let settling = settled[node.id]
        let visited = super.visit(node)
        guard settling == .closureUntried, let closure = visited.as(ClosureExprSyntax.self) else {
            return visited
        }
        return ExprSyntax(closure.with(\.statements, OwnThrows().rewrite(closure.statements)
            .cast(CodeBlockItemListSyntax.self)))
    }

    override func visit(_ node: DoStmtSyntax) -> StmtSyntax {
        let settling = settled[node.id]
        let visited = super.visit(node)
        guard settling == .uncaught, let done = visited.as(DoStmtSyntax.self) else {
            return visited
        }
        return uncaught(done)
    }

    override func visit(_ node: ThrowStmtSyntax) -> StmtSyntax {
        guard settled[node.id] == .unthrown else {
            return super.visit(node)
        }
        return ended(node)
    }
}

/// What ending the process on a panic says, before what was thrown.
private let unwindingPanic = "rydshift: a panic that unwinds, in a program that aborts on one: "

/// A `try` of what still throws, in a function that throws nothing. The call stays an expression,
/// so the `do` that catches it is a closure called at once. Reaching the throw ends the process
/// and names what was thrown, as a `throw` nothing reaches does.
func forced(_ tried: TryExprSyntax) -> ExprSyntax {
    let source = """
        {
            do {
                return try rydshiftForcedTried
            } catch let failure {
                fatalError("\(unwindingPanic)\\(failure)")
            }
        }()
        """
    let rewritten = TriedSplice(tried.expression.trimmed).rewrite(Parser.parse(source: source))
    guard let spliced = rewritten.as(SourceFileSyntax.self),
        let item = spliced.statements.first?.item, case .expr(let expression) = item,
        let call = expression.as(FunctionCallExprSyntax.self)
    else {
        preconditionFailure("the forced try is written as a call")
    }
    return ExprSyntax(call)
        .with(\.leadingTrivia, tried.leadingTrivia)
        .with(\.trailingTrivia, tried.trailingTrivia)
}

/// Puts the tried expression where the template names it.
private final class TriedSplice: SyntaxRewriter {
    private let expression: ExprSyntax

    init(_ expression: ExprSyntax) {
        self.expression = expression
        super.init()
    }

    override func visit(_ node: DeclReferenceExprSyntax) -> ExprSyntax {
        guard node.baseName.text == "rydshiftForcedTried" else {
            return super.visit(node)
        }
        return expression
            .with(\.leadingTrivia, node.leadingTrivia)
            .with(\.trailingTrivia, node.trailingTrivia)
    }
}

/// What a `throw` no panic reaches under abort becomes: the end of the process, as reaching it
/// would be an invariant broken, saying what was thrown.
func ended(_ thrown: ThrowStmtSyntax) -> StmtSyntax {
    let message = StringLiteralExprSyntax(
        openingQuote: .stringQuoteToken(),
        segments: StringLiteralSegmentListSyntax([
            .stringSegment(StringSegmentSyntax(content: .stringSegment(unwindingPanic))),
            .expressionSegment(
                ExpressionSegmentSyntax(
                    expressions: LabeledExprListSyntax([
                        LabeledExprSyntax(expression: thrown.expression.trimmed)
                    ]))),
        ]),
        closingQuote: .stringQuoteToken())
    let call = FunctionCallExprSyntax(
        calledExpression: DeclReferenceExprSyntax(baseName: .identifier("fatalError")),
        leftParen: .leftParenToken(),
        arguments: LabeledExprListSyntax([LabeledExprSyntax(expression: message)]),
        rightParen: .rightParenToken())
    return StmtSyntax(ExpressionStmtSyntax(expression: call))
        .with(\.leadingTrivia, thrown.leadingTrivia)
        .with(\.trailingTrivia, thrown.trailingTrivia)
}

/// The `do` of `done` without its `catch`es, and without the error type it caught.
func uncaught(_ done: DoStmtSyntax) -> StmtSyntax {
    let body = done.body.with(\.trailingTrivia, done.trailingTrivia)
    return StmtSyntax(done.with(\.throwsClause, nil).with(\.catchClauses, []).with(\.body, body))
}

/// The node of `tree` each of `diagnostics` asks settling of, by what it asks.
func settlings(
    _ diagnostics: [Diagnostic], in tree: SourceFileSyntax, file: String
) throws -> [SyntaxIdentifier: Settling] {
    let converter = SourceLocationConverter(fileName: file, tree: tree)
    var found: [SyntaxIdentifier: Settling] = [:]
    for diagnostic in diagnostics {
        guard let settling = Settling(diagnostic) else {
            continue
        }
        let reported = converter.position(ofLine: diagnostic.line, column: diagnostic.column)
        // What a macro expands to is reported where the macro ends: just past its last token.
        let position = diagnostic.expanded ? reported.advanced(by: -1) : reported
        guard let token = tree.token(at: position) else {
            throw Failure("no token at \(diagnostic.described)")
        }
        let node: Syntax
        switch settling {
        case .untried:
            node = try enclosing(TryExprSyntax.self, token, diagnostic)
        case .forced:
            node = try enclosing(TryExprSyntax.self, token, diagnostic)
            if inClosure(node) {
                throw Failure(
                    "a closure that no longer throws calls what a cancellation passes through, which"
                        + " only its contextual type can say it may: \(diagnostic.described)")
            }
        case .uncaught:
            node = try enclosing(DoStmtSyntax.self, token, diagnostic)
        case .unthrown:
            node = try enclosing(ThrowStmtSyntax.self, token, diagnostic)
        case .macroUntried, .macroRetried, .macroClosuresUntried:
            node = try enclosing(MacroExpansionExprSyntax.self, token, diagnostic)
        case .undiscarded:
            node = try enclosing(SequenceExprSyntax.self, token, diagnostic)
        case .unread:
            node = try enclosing(IdentifierPatternSyntax.self, token, diagnostic)
        case .closureUntried:
            guard let closure = convertedClosure(token) else {
                throw Failure("a conversion of what is no closure: \(diagnostic.described)")
            }
            node = Syntax(closure)
        }
        switch (found[node.id], settling) {
        case (.macroUntried, .macroRetried), (.macroRetried, .macroUntried):
            found[node.id] = .macroClosuresUntried
        default:
            found[node.id] = settling
        }
    }
    return found
}

/// The closure a conversion is reported at: one whose brace `token` is, the closure a local
/// `let` named by `token` is initialized with, in a block around it, or the first closure of the
/// statement that begins at `token` or after it, as an assignment's `=` is reported.
private func convertedClosure(_ token: TokenSyntax) -> ClosureExprSyntax? {
    if let closure = token.parent?.as(ClosureExprSyntax.self), closure.leftBrace.id == token.id {
        return closure
    }
    guard token.parent?.is(DeclReferenceExprSyntax.self) == true else {
        return followingClosure(token)
    }
    var current = token.parent
    while let syntax = current {
        if let block = syntax.as(CodeBlockItemListSyntax.self) {
            for item in block {
                guard let declared = item.item.as(VariableDeclSyntax.self) else {
                    continue
                }
                for binding in declared.bindings {
                    if binding.pattern.as(IdentifierPatternSyntax.self)?.identifier.text
                        == token.text,
                        let closure = binding.initializer?.value.as(ClosureExprSyntax.self)
                    {
                        return closure
                    }
                }
            }
        }
        current = syntax.parent
    }
    return nil
}

/// The first closure of the statement around `token` that begins at `token` or after it.
private func followingClosure(_ token: TokenSyntax) -> ClosureExprSyntax? {
    var current = token.parent
    while let syntax = current, !syntax.is(CodeBlockItemSyntax.self) {
        current = syntax.parent
    }
    guard let statement = current else {
        return nil
    }
    return statement.tokens(viewMode: .sourceAccurate)
        .first { candidate in
            candidate.position >= token.position && candidate.tokenKind == .leftBrace
                && candidate.parent?.is(ClosureExprSyntax.self) == true
        }?
        .parent?.as(ClosureExprSyntax.self)
}

/// What throws in a closure's own body, and none of a closure in it: its `try`s are removed, its
/// `do`s lose their `catch`es and its `throw`s end the process. The closure is handed on as one
/// that throws nothing, so none of it can throw; one that still does is then a throwing call
/// without `try`, which nothing settles.
private final class OwnThrows: SyntaxRewriter {
    override func visit(_ node: DoStmtSyntax) -> StmtSyntax {
        let visited = super.visit(node)
        guard let done = visited.as(DoStmtSyntax.self), throwsPanic(done.throwsClause) else {
            return visited
        }
        return uncaught(done)
    }

    override func visit(_ node: ThrowStmtSyntax) -> StmtSyntax {
        ended(node)
    }

    override func visit(_ node: TryExprSyntax) -> ExprSyntax {
        let visited = super.visit(node)
        guard let tried = visited.as(TryExprSyntax.self), tried.questionOrExclamationMark == nil
        else {
            return visited
        }
        return tried.expression.with(\.leadingTrivia, tried.leadingTrivia)
    }

    override func visit(_ node: ClosureExprSyntax) -> ExprSyntax {
        ExprSyntax(node)
    }
}

/// The `try`s of each closure in what it rewrites removed, as a closure's own are.
private final class ClosuresUntried: SyntaxRewriter {
    override func visit(_ node: ClosureExprSyntax) -> ExprSyntax {
        ExprSyntax(node.with(\.statements, OwnThrows().rewrite(node.statements)
            .cast(CodeBlockItemListSyntax.self)))
    }
}

/// The nearest `kind` around `token`.
private func enclosing<Kind: SyntaxProtocol>(
    _ kind: Kind.Type, _ token: TokenSyntax, _ diagnostic: Diagnostic
) throws -> Syntax {
    var current: Syntax? = Syntax(token)
    while let syntax = current {
        if syntax.is(kind) {
            return syntax
        }
        current = syntax.parent
    }
    throw Failure("no \(kind) around \(diagnostic.described)")
}

/// Whether the nearest function around `node` is a closure.
private func inClosure(_ node: Syntax) -> Bool {
    var current = node.parent
    while let syntax = current {
        if syntax.is(ClosureExprSyntax.self) {
            return true
        }
        if syntax.is(FunctionDeclSyntax.self) || syntax.is(InitializerDeclSyntax.self)
            || syntax.is(AccessorDeclSyntax.self)
        {
            return false
        }
        current = syntax.parent
    }
    return false
}

/// Every `try` and `throw` in a clause of an `#if` that no platform the module is type-checked
/// for compiles, as `checked` names those that one does, so settling cannot reach them: each is
/// refused.
func conditionalThrows(_ tree: SourceFileSyntax, file: String, checked: Set<String>) -> [String] {
    let converter = SourceLocationConverter(fileName: file, tree: tree)
    return tree.tokens(viewMode: .sourceAccurate).compactMap { token in
        guard token.tokenKind == .keyword(.try) || token.tokenKind == .keyword(.throw) else {
            return nil
        }
        var current = token.parent
        while let syntax = current {
            if let clause = syntax.as(IfConfigClauseSyntax.self),
                !checked.contains(clause.condition?.trimmedDescription ?? "#else")
            {
                let location = token.startLocation(converter: converter)
                return "\(file):\(location.line):\(location.column): `\(token.text)` in an `#if`"
            }
            current = syntax.parent
        }
        return nil
    }
}
