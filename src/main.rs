

use std::fs;
use std::io;


use clap;
use inkwell::context::Context;
use orcin::Compiler;
use orcin::Compiler::code_gen::master::CodeGenerator;
use orcin::Compiler::parser::parsing::Parser;

#[derive(clap::Parser, Debug)]
struct Cli {
    file_name: String,
}



fn main() -> io::Result<()> {





    let cli = <Cli as clap::Parser>::parse();


    let data = fs::read_to_string(cli.file_name)?;


    let main_context = Context::create();

    let compiler = CodeGenerator::new(&main_context, "main");

    let mut parser = Parser::new(data);
    let AST = parser.expression(0.0);
    let result = compiler.compile(&AST);

    dbg!(result);

    Ok(())





}
