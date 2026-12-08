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

#[test]
fn test8() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("(1+1)*3"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Int(6))
    )
    
}


#[test]
fn test9() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("(1+1*3)"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Int(4))
    )
    

}


#[test]
fn test10() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("1+1*3-(1+1)"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Int(2))
    )
    
}

#[test]
fn test11() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("1+1 == 2"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Bool(true))
    )
    
}

#[test]
fn test12() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("1+1 != 2"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Bool(false))
    )
    
}

#[test]
fn test13() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("3 < 2"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Bool(false))
    )
    
}


#[test]
fn test14() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("34.1 < 25.3"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Bool(false))
    )
    
}


#[test]
fn test15() {
    let mut c = Compiler::new();
    let mut p = Parser::new(String::from("30 + 23"));

    c.compile(p.expression(0.0));


    let mut vm = VM::new(c.get_chunk());


    assert_eq!(
        vm.run(),
        Some(Value::Int(30 + 23))
    )
    
}