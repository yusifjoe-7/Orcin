mod lexer;
mod compile;
mod parser;

use std::io::{self, Write};
use std::process::exit;

use orcin::compile::compiler::Compiler;
use orcin::vm::virtual_machine::VM;
use orcin::parser::parsing::Parser;
use clap;

#[derive(clap::Parser, Debug)]
struct Cli {
    file_name: Option<String>,
}



fn run(data: String){
    let mut p = Parser::new(data);
    let ast = p.expression(0.0);
    let mut c = Compiler::new();

    c.compile(ast);

    let mut vm = VM::new(c.get_chunk());

    println!("{:?}", vm.run());
}



fn main() {

    // let data = "2.1 < 2";
    // let scanner = Scanner::new();
    // let result = scanner.scan_tokens(data);

    // dbg!(result);

    // let mut p = Parser::new(String::from("1.1 > 1"));
    // dbg!(&p.tokens);
    

    // let ast = dbg!(p.expression(0.0));

    // let mut c = Compiler::new();
    // c.compile(ast);
    
    // dbg!("The code:", c.get_code());

    // let mut vm = VM::new(c.get_chunk());

    // dbg!(vm.run());




    let cli = <Cli as clap::Parser>::parse();

    if let Some(x) = cli.file_name {
        println!("not suppoerted yet");
    }else{
        loop {
            print!("Orcin > ");
            io::stdout().flush().unwrap();
            let mut input = String::new();
            io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
            if input == "exit\n" {
                exit(0);
            }
            run(input);
        }
    }


}
