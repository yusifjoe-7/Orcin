mod lexer;
mod compile;
mod parser;

use orcin::compile::compiler::Compiler;
use orcin::vm::virtual_machine::VM;

use orcin::lexer::scanning::Scanner;
use orcin::parser::parsing::Parser;



fn main() {
    println!("Hello, world!");

    // let data = "2+2-5*4";
    // let scanner = Scanner::new();
    // let result = scanner.scan_tokens(data);

    // dbg!(result);

    let mut p = Parser::new(String::from("1!=2"));
    dbg!(&p.tokens);
    

    let ast = dbg!(p.expression(0.0));

    let mut c = Compiler::new();
    c.compile(ast);
    
    dbg!("The code:", c.get_code());

    let mut vm = VM::new(c.get_chunk());

    dbg!(vm.run());


}
