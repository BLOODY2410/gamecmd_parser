use clap::{Parser, Subcommand, CommandFactory};
use gamecmd_parser::check_commands_in_file;
use std::process;

#[derive(Parser)]
#[command(
    name = "gamecmd_parser",
    about = "A parser that checks if game console commands are written correctly.",
    disable_help_subcommand = true,
    subcommand_required = false
)]
struct Cli{
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands{
    Parse{
        #[arg(value_name = "FILE")]
        file: String,
    },
    Help,
    Credits,
}

fn main() {
    let cli = Cli::parse();

    match cli.command{
        Some(Commands::Parse{ file }) =>{
            if let Err(err) = run_parse(&file){
                eprintln!("Error: {err}");
                process::exit(1);
            }
        }
        Some(Commands::Help) =>{
            let mut cmd = Cli::command();
            cmd.print_help().expect("failed to print help");
            println!();
        }
        Some(Commands::Credits) =>{
            print_credits();
        }
        None =>{
            let mut cmd = Cli::command();
            cmd.print_help().expect("failed to print help");
            println!();
        }
    }
}


fn run_parse(path: &str) -> Result<(), Box<dyn std::error::Error>>{
    let checks = check_commands_in_file(path)?;

    for check in checks{
        if check.ok{
            println!("Line {}: OK  -> {}", check.line_no, check.text);
        } else{
            eprintln!(
                "Line {}: ERR -> {}",
                check.line_no,
                check
                    .error_message
                    .unwrap_or_else(|| "unknown error".to_string())
            );
        }
    }

    Ok(())
}

fn print_credits(){
    println!("gamecmd_parser – Game Command Parser");
    println!("Author: Artem (BLOODY2410)");
    println!("Course project: Rust parser for game console commands.");
}
