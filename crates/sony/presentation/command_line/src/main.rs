mod arguments;

use arguments::SonyArguments;
use clap::Parser;
use std::io::{self, stderr, stdout};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let sony_arguments = SonyArguments::parse();
    let report = stdout();
    let errors = stderr();
    sony_arguments.try_respond_exit_code(report, errors)
}
