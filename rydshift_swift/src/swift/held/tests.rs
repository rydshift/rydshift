use super::holding_closures;
use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Expression, File, Statement, Type};

/// A static whose value, made in a closure, hands a function named as a value to a call.
fn static_handing_a_function() -> File {
    let function = Type::Function {
        params: vec![Type::named("Swift", &["Int32"])],
        throws: Some(Box::new(panics().ty)),
        output: Box::new(Type::named("Swift", &["Int32"])),
    };
    let handed = Expression::FunctionValue {
        value: Box::new(Expression::Name("doubled".to_owned())),
        ty: function.clone(),
    };
    let made = Expression::Closure {
        params: Vec::new(),
        throws: Some(panics()),
        output: function.clone(),
        body: vec![Statement::Return(Some(
            Expression::Name("Pointer".to_owned()).call(vec![handed]),
        ))],
    };
    File {
        imports: Vec::new(),
        declarations: vec![Declaration::Static {
            name: "TABLE".to_owned(),
            ty: function,
            value: Expression::Name("evaluated".to_owned()).call(vec![made]),
        }],
    }
}

#[test]
fn holds_a_function_a_static_hands_on_in_a_constant_of_its_type() {
    let file = holding_closures(static_handing_a_function());
    let Some(Declaration::Static { value, .. }) = file.declarations.first() else {
        panic!("the static is kept");
    };
    let Expression::Call { arguments, .. } = value else {
        panic!("the static is still made by its call");
    };
    let Some(Expression::Closure { body, .. }) = arguments.first().map(|argument| &argument.value)
    else {
        panic!("the static is still made in its closure");
    };
    assert!(
        matches!(
            body.first(),
            Some(Statement::Let { name, ty: Some(Type::Function { .. }), .. })
                if name == "called_closure_0"
        ),
        "the function is held before the call that is handed it"
    );
    assert!(matches!(
        body.get(1),
        Some(Statement::Return(Some(Expression::Call { arguments, .. })))
            if matches!(arguments.first().map(|argument| &argument.value),
                Some(Expression::Name(name)) if name == "called_closure_0")
    ));
}
