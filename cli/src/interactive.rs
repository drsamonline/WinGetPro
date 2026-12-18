use std::io::{self, Write};

use crate::model::{
    InstallMode, InstallOptions, OutputFormat, SearchOptions, UninstallMode, UninstallOptions,
    UpdateMode, UpdateOptions, UpdateTarget,
};
use crate::runner::ProcessRunner;
use crate::workflow::execute_action;
use crate::cli::Action;

fn prompt_line(label: &str) -> Result<String, String> {
    print!("{label}");
    io::stdout().flush().map_err(|e| format!("stdout flush failed: {e}"))?;
    let mut buf = String::new();
    io::stdin()
        .read_line(&mut buf)
        .map_err(|e| format!("stdin read failed: {e}"))?;
    Ok(buf.trim().to_string())
}

fn require_nonempty_input(label: &str) -> Result<Option<String>, String> {
    let val = prompt_line(label)?;
    if val.is_empty() {
        println!("Cancelled (empty input).");
        Ok(None)
    } else {
        Ok(Some(val))
    }
}

fn print_menu() {
    println!("\n=== WinGetPro (wgpro) ===");
    println!("  [1] Search Apps            [6] Update All Apps");
    println!("  [2] Install App            [7] Force Update All / App");
    println!("  [3] Force Install App      [8] List / Show App");
    println!("  [4] Uninstall App          [9] WinGet Doctor");
    println!("  [5] Force Uninstall App    [0] Exit");
}

pub fn run_interactive(runner: &dyn ProcessRunner) -> Result<i32, String> {
    loop {
        print_menu();
        let choice = prompt_line("Select [0-9]: ")?;
        if choice == "0" || choice.eq_ignore_ascii_case("q") {
            return Ok(0);
        }
        if let Some(action) = build_menu_action(&choice)? {
            match execute_action(action, runner) {
                Ok(code) if code != 0 => eprintln!("Command exited with code {code}"),
                Ok(_) => {}
                Err(err) => eprintln!("Error: {err}"),
            }
        }
    }
}

fn build_menu_action(choice: &str) -> Result<Option<Action>, String> {
    match choice {
        "1" => Ok(require_nonempty_input("Search query: ")?.map(|q| {
            Action::Search(SearchOptions {
                query: q,
                exact: false,
                source: None,
                count: None,
                format: OutputFormat::Table,
            })
        })),
        "2" => build_install_choice(InstallMode::Standard),
        "3" => build_install_choice(InstallMode::Force),
        "4" => build_uninstall_choice(UninstallMode::Standard),
        "5" => build_uninstall_choice(UninstallMode::Force),
        "6" => Ok(Some(Action::Update(UpdateOptions {
            target: UpdateTarget::All, mode: UpdateMode::Standard, silent: true, allow_reboot: false,
        }))),
        "7" => {
            let tgt = prompt_line("Package ID/Name (leave blank for ALL): ")?;
            let target = if tgt.is_empty() { UpdateTarget::All } else { UpdateTarget::Package(tgt) };
            Ok(Some(Action::Update(UpdateOptions {
                target, mode: UpdateMode::Force, silent: true, allow_reboot: false,
            })))
        }
        "8" => Ok(Some(Action::List {
            query: nonempty_opt(prompt_line("Filter query (blank = all): ")?),
            format: OutputFormat::Table,
        })),
        "9" => Ok(Some(Action::Doctor)),
        _ => {
            println!("Invalid selection.");
            Ok(None)
        }
    }
}

fn build_install_choice(mode: InstallMode) -> Result<Option<Action>, String> {
    Ok(require_nonempty_input("Package ID or Name: ")?.map(|p| {
        Action::Install(InstallOptions {
            package: p, mode, exact: false, silent: mode == InstallMode::Force, scope: None, version: None,
        })
    }))
}

fn build_uninstall_choice(mode: UninstallMode) -> Result<Option<Action>, String> {
    let is_force = mode == UninstallMode::Force;
    Ok(require_nonempty_input("Package ID or Name: ")?.map(|p| {
        Action::Uninstall(UninstallOptions {
            package: p, mode, exact: false, silent: is_force, purge: is_force, all_versions: is_force,
        })
    }))
}

fn nonempty_opt(s: String) -> Option<String> {
    if s.is_empty() { None } else { Some(s) }
}
