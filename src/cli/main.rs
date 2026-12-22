

use std::fs;
use std::io;


use clap::{self, Subcommand};


mod new;
mod run;

#[derive(clap::Parser, Debug)]
#[command(name = "orcin")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    New {
        name: String,
    },
    Run
}


#[tokio::main]
async fn main() -> io::Result<()> {





    let cli = <Cli as clap::Parser>::parse();


    

    match cli.command {
        Commands::New { name } => new::new_project(&name).await,
        Commands::Run  => run::run_project(),
    }


    // let main_context = Context::create();

    

    // let mut parser = Parser::new(data, &main_context);

    // parser.parse();
    // parser.compiler.builder
    //     .build_return(Some(
    //         &parser.compiler.context.i32_type().const_zero()
    //     ))
    //     .unwrap();

    // dbg!("we got there");

    // let res = generate_object_file(parser.compiler.get_module());

    // if let Err(s) = dbg!(res){
    //     println!("s")
    // }


    // Ok(())





}
