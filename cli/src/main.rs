use std::env;
use std::process::ExitCode;

use wgpro::cli::parse_args;
use wgpro::runner::SystemRunner;
use wgpro::workflow::execute_action;

fn main() -> ExitCode {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let action = match parse_args(&raw_args) {
        Ok(act) => act,
        Err(err) => {
            eprintln!("wgpro: {err}");
            return ExitCode::from(2);
        }
    };
    let runner = SystemRunner;
    match execute_action(action, &runner) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(code) => ExitCode::from((code.clamp(1, 255)) as u8),
        Err(err) => {
            eprintln!("wgpro error: {err}");
            ExitCode::FAILURE
        }
    }
}
