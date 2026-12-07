mod lexer;
mod compiler;
mod parser;

use crate::lexer::scanning::Scanner;
use crate::parser::parsing::Parser;



fn main() {
    println!("Hello, world!");

    let data = "2+2-5*4";
    let scanner = Scanner::new();
    let result = scanner.scan_tokens(data);

    dbg!(result);
}
