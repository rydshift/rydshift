import SwiftSyntax

/// The names of what the runtime's tests declare that observes a panic, which a runtime that
/// aborts on one cannot run: each function that catches one, expects a throw or the process to
/// exit, panics on purpose or names what a panic is, or names what does. A type observes one
/// where a member of it other than a test does, as a witness that panics on purpose: it goes
/// whole, as a type without one of its members conforms to nothing. A name is all a call says
/// syntactically, so what shares one is taken to observe a panic too, which only leaves a test
/// out; a label, a parameter or a member's name refers to none of them, and does not count.
func panicObserving(_ trees: [SourceFileSyntax]) -> Set<String> {
    var bodies: [String: [Syntax]] = [:]
    for tree in trees {
        for statement in tree.statements {
            let item = Syntax(statement.item)
            // A declaration names what it stands on in its signature as well as in its body.
            if let function = item.as(FunctionDeclSyntax.self) {
                bodies[function.name.text, default: []].append(item)
            } else if let type = declaredType(item) {
                for member in type.members.members {
                    if let test = member.decl.as(FunctionDeclSyntax.self), isTest(test) {
                        bodies[test.name.text, default: []].append(Syntax(test))
                    } else {
                        bodies[type.name, default: []].append(Syntax(member))
                    }
                }
            }
        }
    }
    var observing = Set(
        bodies.filter { _, found in found.contains(where: observesDirectly) }.keys)
    var grew = true
    while grew {
        grew = false
        for (name, found) in bodies where !observing.contains(name) {
            let names = found.contains { body in
                body.tokens(viewMode: .sourceAccurate).contains { token in
                    observing.contains(token.text) && refers(token)
                }
            }
            if names {
                observing.insert(name)
                grew = true
            }
        }
    }
    return observing
}

/// Whether `token` names a declaration where it stands: an expression or a type made of the name
/// alone, or the base of a member reached through it. A member reached through a value or a type
/// is the type's, never a function or a type the tests declare at the top.
private func refers(_ token: TokenSyntax) -> Bool {
    if let type = token.parent?.as(IdentifierTypeSyntax.self) {
        return type.name.id == token.id
    }
    guard let reference = token.parent?.as(DeclReferenceExprSyntax.self),
        reference.baseName.id == token.id
    else {
        return false
    }
    guard let member = reference.parent?.as(MemberAccessExprSyntax.self) else {
        return true
    }
    return member.declName.id != reference.id
}

/// Whether `function` is a test.
private func isTest(_ function: FunctionDeclSyntax) -> Bool {
    function.attributes.contains { attribute in
        attribute.as(AttributeSyntax.self)?.attributeName.trimmedDescription == "Test"
    }
}

/// The name and the members of the struct, enum, class or actor `node` declares, or of the type
/// an extension extends, whose members count as the type's.
private func declaredType(_ node: Syntax) -> (name: String, members: MemberBlockSyntax)? {
    if let extended = node.as(ExtensionDeclSyntax.self) {
        return (extended.extendedType.trimmedDescription, extended.memberBlock)
    }
    if let type = node.as(StructDeclSyntax.self) { return (type.name.text, type.memberBlock) }
    if let type = node.as(EnumDeclSyntax.self) { return (type.name.text, type.memberBlock) }
    if let type = node.as(ClassDeclSyntax.self) { return (type.name.text, type.memberBlock) }
    if let type = node.as(ActorDeclSyntax.self) { return (type.name.text, type.memberBlock) }
    return nil
}

/// What a test names where it panics on purpose or reads what a panic is. `Panic` alone is not
/// among them: every closure the tests hand the runtime throws one.
private let panicking: Set<String> = [
    "raise", "catchUnwind", "resumeUnwind", "panicAny", "PanicHook", "panicking", "droppedFuture",
]

/// Whether `body` catches a panic, expects a throw or an exit, or panics on purpose itself.
private func observesDirectly(_ body: Syntax) -> Bool {
    body.tokens(viewMode: .sourceAccurate).contains { token in
        if token.tokenKind == .keyword(.catch) || panicking.contains(token.text) {
            return true
        }
        guard let expansion = token.parent?.as(MacroExpansionExprSyntax.self),
            expansion.macroName.id == token.id,
            ["expect", "require"].contains(token.text)
        else {
            return false
        }
        let label = expansion.arguments.first?.label?.text
        return label == "throws" || label == "processExitsWith"
    }
}

/// Leaves out of a file of the tests what `observing` names: a function or a type the file
/// declares, and a test a type of it declares.
final class ObservingRemover: SyntaxRewriter {
    private let observing: Set<String>

    init(_ observing: Set<String>) {
        self.observing = observing
        super.init(viewMode: .sourceAccurate)
    }

    override func visit(_ node: SourceFileSyntax) -> SourceFileSyntax {
        let kept = node.statements.filter { statement in
            let item = Syntax(statement.item)
            if let function = item.as(FunctionDeclSyntax.self) {
                return !observing.contains(function.name.text)
            }
            return declaredType(item).map { type in !observing.contains(type.name) } ?? true
        }
        return super.visit(node.with(\.statements, kept))
    }

    override func visit(_ node: MemberBlockItemListSyntax) -> MemberBlockItemListSyntax {
        super.visit(
            node.filter { member in
                guard let test = member.decl.as(FunctionDeclSyntax.self), isTest(test) else {
                    return true
                }
                return !observing.contains(test.name.text)
            })
    }
}
