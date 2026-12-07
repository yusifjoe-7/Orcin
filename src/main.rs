use crate::lexer::scanning::Scanner;

mod lexer;

fn main() {
    println!("Hello, world!");

    let data = "2+2-5*4";
    let scanner = Scanner::new();
    let result = scanner.scan_tokens(data);

    dbg!(result);
}
