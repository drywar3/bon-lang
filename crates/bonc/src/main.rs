use clap::{Command, arg};

mod compile;

fn main() {
    let cmd = Command::new("bonc")
        .about("Bon compiler driver")
        .subcommand_required(true)
        .subcommand(
            Command::new("build")
                .about("Builds a bon module")
                .arg(arg!(<INPUT> "The path to the `.bon` file to build"))
                .arg(arg!(--run "Run the executable after compilation"))
                .arg_required_else_help(true))
        .subcommand(
            Command::new("check")
                .about("Run only semantic analysis on a bon module"));

    let matches = cmd.try_get_matches().unwrap_or_else(|error| {
        eprintln!("ERROR: {}", error);
        std::process::exit(1);
    });

    match matches.subcommand() {
        Some(("build", sub_matches)) => {
            let input_path = sub_matches.get_one::<String>("INPUT").expect("required");
            println!("INFO: building `{input_path}`");

            let mut ctx = compile::Context::new().unwrap_or_else(|err| {
                eprintln!("ERROR: {err}");
                std::process::exit(1);
            });

            if let Some(program) = ctx.compile_module_to_program(input_path) {
                println!("program = {program:?}");
            } else {
                todo!("report errors");
            }
        },
        _ => todo!(),
    }
}
