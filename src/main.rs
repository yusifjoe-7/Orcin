mod lexer;
mod compiler;

use crate::lexer::scanning::Scanner;
use crate::compiler::parser;



fn main() {
    println!("Hello, world!");

    let data = "2+2-5*4";
    let scanner = Scanner::new();
    let result = scanner.scan_tokens(data);

    dbg!(result);
}
