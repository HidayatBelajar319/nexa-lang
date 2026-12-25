#[allow(dead_code)]
mod ast;
mod interpreter;
mod lexer;
mod parser;
mod typecheck;

use std::env;
use std::fs;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!(
        "NEXA {VERSION}\n\
         A readable, statically typed language in early development.\n\n\
         USAGE:\n\
         nexa <COMMAND> [OPTIONS]\n\n\
         COMMANDS:\n\
         lex <FILE>    Tokenize a NEXA source file\n\
         parse <FILE>  Parse a NEXA source file and print its AST\n\
         check <FILE> Type-check a NEXA source file\n\
         run <FILE>    Type-check and execute a NEXA source file\n\
         help          Show this help message\n\
         version       Show compiler version"
    );
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print_help();
        return Ok(());
    };

    match command.as_str() {
        "help" | "--help" | "-h" => print_help(),
        "version" | "--version" | "-V" => println!("NEXA {VERSION}"),
        "lex" | "parse" | "check" | "run" => {
            let should_parse = command == "parse";
            let should_check = command == "check";
            let should_run = command == "run";
            let path = args.next().ok_or_else(|| {
                "missing source file\nUsage: nexa <lex|parse|check|run> <FILE>".to_string()
            })?;

            if args.next().is_some() {
                return Err("unexpected extra argument".to_string());
            }

            let source = fs::read_to_string(&path)
                .map_err(|error| format!("cannot read '{path}': {error}"))?;
            let tokens = lexer::lex(&source).map_err(|error| format!("{path}: {error}"))?;

            if should_parse || should_check || should_run {
                let statements =
                    parser::parse(&tokens).map_err(|error| format!("{path}: {error}"))?;

                if should_check || should_run {
                    typecheck::check(&statements)
                        .map_err(|error| format!("{path}: type error: {error}"))?;
                }

                if should_run {
                    interpreter::run(&statements)
                        .map_err(|error| format!("{path}: {error}"))?;
                } else if should_check {
                    println!("Type check passed: {path}");
                } else {
                    println!("{statements:#?}");
                }
            } else {
                for token in tokens {
                    println!("{:>4}:{:<3} {:?}", token.line, token.column, token.kind);
                }
            }
        }
        other => {
            return Err(format!(
                "unknown command '{other}'\nRun 'nexa help' for usage."
            ));
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
