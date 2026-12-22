
use inkwell::context::Context;
use orcin::Compiler::backend::file_gen::generate_object_file;
use orcin::Compiler::parser::parsing::Parser;
use std::{env, fs, process::Command};

fn linking() -> Result<(), Box<dyn std::error::Error>> {
    let output = match env::consts::OS {
        "linux" => "./build/program",
        "windows" => "./build/program.exe",
        other => return Err(format!("unsupported OS: {other}").into()),
    };

    let status = Command::new("gcc")
        .args(["./build/obj/output.o", "./build/obj/std.o", "-o", output])
        .status()?;

    if !status.success() {
        // return Err(format!("linking failed: {status}").into());
        panic!("status code: {}", status.success())
    }
    Ok(())
}

fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let program = if cfg!(windows) {
        "./build/program.exe"
    } else {
        "./build/program"
    };

    let status = Command::new(program).status()?;

    if !status.success() {
        return Err(format!("program failed: {status}").into());
    }
    Ok(())
}


pub fn run_project() -> std::io::Result<()>{
    let main_context = Context::create();

    let  dir = String::from("./main.orn");
    

    let data = fs::read_to_string(dir)?;

    let mut parser = Parser::new(data, &main_context);

    parser.parse();
    parser.compiler.builder
        .build_return(Some(
            &parser.compiler.context.i32_type().const_zero()
        ))
        .unwrap();


   if let Err(e) = generate_object_file(parser.compiler.get_module()) {
    eprintln!("object generation failed: {e}");
    std::process::exit(1);
}

    linking();
    execute();

    Ok(())
}