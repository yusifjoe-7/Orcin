mod lexer;
mod compil;
mod parser;

use crate::lexer::scanning::Scanner;
use crate::parser::parsing::Parser;



fn main() {
    println!("Hello, world!");

    let data = "2+2-5*4";
    let scanner = Scanner::new();
    let result = scanner.scan_tokens(data);

    dbg!(result);

    let mut p = Parser::new(String::from("1+2*3-2"));
    

    dbg!(p.expression(0.0));
}
