

use std::fs;
use std::io;


use clap;
use inkwell::context::Context;
use orcin::Compiler;
use orcin::Compiler::backend::file_gen::generate_object_file;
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

    

    let mut parser = Parser::new(data, &main_context);

    parser.parse();
    parser.compiler.builder
        .build_return(Some(
            &parser.compiler.context.i32_type().const_zero()
        ))
        .unwrap();

    dbg!("we got there");

    let res = generate_object_file(parser.compiler.get_module());

    if let Err(s) = dbg!(res){
        println!("s")
    }


    Ok(())





}
