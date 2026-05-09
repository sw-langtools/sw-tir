use sw_tir::{IRBuilder, Module, ParseError, Type, parse_module};

#[test]
fn module_constructs() {
    let m = Module::new("test");
    assert_eq!(m.name, "test");
    assert!(m.functions.is_empty());
    assert!(m.globals.is_empty());
}

#[test]
fn module_to_text_includes_name() {
    let m = Module::new("foo");
    let text = m.to_text();
    assert!(text.contains("foo"));
    assert!(text.contains("0 functions"));
}

#[test]
fn builder_fresh_ids_are_unique() {
    let mut b = IRBuilder::new();
    let v0 = b.fresh_value();
    let v1 = b.fresh_value();
    let bk0 = b.fresh_block();
    let bk1 = b.fresh_block();
    assert_ne!(v0, v1);
    assert_ne!(bk0, bk1);
}

#[test]
fn parser_returns_not_implemented() {
    let result = parse_module("anything");
    assert!(matches!(result, Err(ParseError::NotImplemented)));
}

#[test]
fn type_variants_compile() {
    let _ = [
        Type::I1,
        Type::I8,
        Type::I16,
        Type::I32,
        Type::I64,
        Type::Void,
    ];
    let _ = Type::Ptr(Box::new(Type::I8));
    let _ = Type::Array(Box::new(Type::I32), 4);
}
