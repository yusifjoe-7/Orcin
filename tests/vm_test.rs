use orcin::{compile::compiler::Compiler, lexer::tokens::Value, parser::parsing::Parser, vm::virtual_machine::VM};




#[test]
fn test6() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("1+2*3-2"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Int(5))
    )
    

}


#[test]
fn test7() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("1+1*3-2/5"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Int(4))
    )
    

}