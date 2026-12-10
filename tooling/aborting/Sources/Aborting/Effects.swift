import SwiftSyntax

/// Takes `throws(Panic)` out of every declaration, accessor, closure and function type but those
/// a future's cancellation passes through: what takes a `Resumption`, and `Resumption`'s own
/// members, which throw `Panic.droppedFuture` where a suspended future is dropped. Under abort
/// nothing else throws, as a panic ends the process where it begins.
final class EffectRemover: SyntaxRewriter {
    override func visit(_ node: FunctionEffectSpecifiersSyntax) -> FunctionEffectSpecifiersSyntax {
        guard throwsPanic(node.throwsClause), !cancels(Syntax(node)) else {
            return super.visit(node)
        }
        return super.visit(node.with(\.throwsClause, nil))
    }

    override func visit(_ node: TypeEffectSpecifiersSyntax) -> TypeEffectSpecifiersSyntax {
        guard throwsPanic(node.throwsClause), !cancels(Syntax(node)) else {
            return super.visit(node)
        }
        return super.visit(node.with(\.throwsClause, nil))
    }

    override func visit(_ node: AccessorEffectSpecifiersSyntax) -> AccessorEffectSpecifiersSyntax {
        guard throwsPanic(node.throwsClause), !cancels(Syntax(node)) else {
            return super.visit(node)
        }
        return super.visit(node.with(\.throwsClause, nil))
    }
}

/// Whether `clause` throws the runtime's `Panic`.
func throwsPanic(_ clause: ThrowsClauseSyntax?) -> Bool {
    guard let thrown = clause?.type?.trimmedDescription else {
        return false
    }
    return thrown == "Panic" || thrown == "RydshiftMirror.Panic"
}

/// Whether the effects at `node` are those of something a cancellation passes through: a
/// function, an initializer, a closure or a function type that takes a `Resumption`, or a member
/// of `Resumption` itself.
private func cancels(_ node: Syntax) -> Bool {
    var current = node.parent
    while let syntax = current {
        if let function = syntax.as(FunctionTypeSyntax.self) {
            return names(Syntax(function.parameters), "Resumption")
        }
        if let closure = syntax.as(ClosureSignatureSyntax.self) {
            return closure.parameterClause.map { value in names(Syntax(value), "Resumption") } ?? false
        }
        if let signature = syntax.as(FunctionSignatureSyntax.self) {
            return names(Syntax(signature.parameterClause), "Resumption") || inResumption(syntax)
        }
        if syntax.is(AccessorDeclSyntax.self) {
            return inResumption(syntax)
        }
        current = syntax.parent
    }
    return false
}

/// Whether `node` is declared in `Resumption`.
private func inResumption(_ node: Syntax) -> Bool {
    var current = node.parent
    while let syntax = current {
        if let declared = syntax.as(EnumDeclSyntax.self) {
            return declared.name.text == "Resumption"
        }
        current = syntax.parent
    }
    return false
}

/// Whether `node` names `type` among its tokens.
private func names(_ node: Syntax, _ type: String) -> Bool {
    node.tokens(viewMode: .sourceAccurate).contains { token in token.text == type }
}
