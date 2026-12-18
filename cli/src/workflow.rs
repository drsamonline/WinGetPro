use crate::cli::{help_text, Action};
use crate::command_spec::{
    build_export_spec, build_import_spec, build_install_spec, build_list_spec,
    build_msi_uninstall_spec, build_pin_spec, build_search_spec, build_show_spec,
    build_source_repair_specs, build_uninstall_spec, build_upgrade_list_spec, build_upgrade_spec,
};
use crate::interactive::run_interactive;
use crate::model::{
    CommandSpec, InstallMode, InstallOptions, OutputFormat, UninstallMode, UninstallOptions,
    UpdateMode, UpdateOptions, UpdateTarget,
};
use crate::parser::{package_rows_to_json, parse_reg_msi_matches, parse_winget_table};
use crate::runner::ProcessRunner;

pub fn execute_action(action: Action, runner: &dyn ProcessRunner) -> Result<i32, String> {
    match action {
        Action::Interactive => run_interactive(runner),
        Action::Help => {
            println!("{}", help_text());
            Ok(0)
        }
        Action::Version => {
            println!("wgpro 1.1.0");
            Ok(0)
        }
        Action::Doctor => run_doctor(runner),
        Action::SourceRepair => run_source_repair(runner),
        Action::Search(opts) => run_formatted_query(&build_search_spec(&opts), opts.format, runner),
        Action::List { query, format } => {
            run_formatted_query(&build_list_spec(query.as_deref()), format, runner)
        }
        Action::Upgrades { format } => run_formatted_query(&build_upgrade_list_spec(), format, runner),
        Action::Show(pkg) => runner.run_streaming(&build_show_spec(&pkg)),
        Action::Install(opts) => execute_install(opts, runner),
        Action::Uninstall(opts) => execute_uninstall(opts, runner),
        Action::Update(opts) => execute_update(opts, runner),
        Action::Pin(pin) => runner.run_streaming(&build_pin_spec(&pin)),
        Action::Export { path, include_versions } => {
            runner.run_streaming(&build_export_spec(&path, include_versions))
        }
        Action::Import { path } => runner.run_streaming(&build_import_spec(&path)),
    }
}

fn run_formatted_query(
    spec: &CommandSpec,
    format: OutputFormat,
    runner: &dyn ProcessRunner,
) -> Result<i32, String> {
    if format == OutputFormat::Table {
        return runner.run_streaming(spec);
    }
    let res = runner.run_captured(spec)?;
    let rows = parse_winget_table(&res.stdout);
    println!("{}", package_rows_to_json(&rows));
    Ok(res.exit_code)
}

fn run_source_repair(runner: &dyn ProcessRunner) -> Result<i32, String> {
    for spec in build_source_repair_specs() {
        let code = runner.run_streaming(&spec)?;
        if code != 0 {
            return Ok(code);
        }
    }
    Ok(0)
}

fn run_doctor(runner: &dyn ProcessRunner) -> Result<i32, String> {
    let ver = runner.run_streaming(&CommandSpec::new("winget.exe", vec!["--version".into()]))?;
    let src = runner.run_streaming(&CommandSpec::new(
        "winget.exe",
        vec!["source".into(), "list".into()],
    ))?;
    Ok(if ver != 0 { ver } else { src })
}

fn execute_install(mut opts: InstallOptions, runner: &dyn ProcessRunner) -> Result<i32, String> {
    let code = runner.run_streaming(&build_install_spec(&opts))?;
    if code != 0 && opts.mode == InstallMode::Force && opts.scope.is_none() {
        eprintln!("[wgpro] Force install failed (exit {code}); retrying with --scope machine...");
        opts.scope = Some("machine".into());
        return runner.run_streaming(&build_install_spec(&opts));
    }
    Ok(code)
}

fn execute_uninstall(opts: UninstallOptions, runner: &dyn ProcessRunner) -> Result<i32, String> {
    let code = runner.run_streaming(&build_uninstall_spec(&opts))?;
    if code == 0 || opts.mode != UninstallMode::Force {
        return Ok(code);
    }
    try_msi_registry_fallback(&opts.package, code, runner)
}

fn try_msi_registry_fallback(
    package: &str,
    prior_code: i32,
    runner: &dyn ProcessRunner,
) -> Result<i32, String> {
    let query_term = package.rsplit('.').next().unwrap_or(package).trim();
    if query_term.len() < 3 {
        return Ok(prior_code);
    }
    eprintln!("[wgpro] winget uninstall --force exited {prior_code}; checking MSI registry entries...");
    let hives = [
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let mut matches = Vec::new();
    for hive in hives {
        let spec = CommandSpec::new(
            "reg.exe",
            vec!["query".into(), hive.into(), "/s".into(), "/v".into(), "DisplayName".into()],
        );
        let res = runner.run_captured(&spec)?;
        matches.extend(parse_reg_msi_matches(&res.stdout, query_term));
    }
    if matches.len() > 1 {
        let summary = matches.iter().map(|(n, g)| format!("{n} ({g})")).collect::<Vec<_>>().join(", ");
        return Err(format!("Ambiguous MSI matches for '{query_term}': {summary}. Pass a fuller package name."));
    }
    if let Some((display_name, guid)) = matches.into_iter().next() {
        eprintln!("[wgpro] Force-uninstalling MSI '{display_name}' ({guid})...");
        return runner.run_streaming(&build_msi_uninstall_spec(&guid));
    }
    Ok(prior_code)
}

fn execute_update(opts: UpdateOptions, runner: &dyn ProcessRunner) -> Result<i32, String> {
    let bulk_code = runner.run_streaming(&build_upgrade_spec(&opts))?;
    if bulk_code == 0 || opts.mode != UpdateMode::Force {
        return Ok(bulk_code);
    }
    match &opts.target {
        UpdateTarget::All => retry_remaining_upgrades(&opts, runner),
        UpdateTarget::Package(pkg) => force_reinstall_upgrade(pkg, &opts, bulk_code, runner),
    }
}

fn retry_remaining_upgrades(opts: &UpdateOptions, runner: &dyn ProcessRunner) -> Result<i32, String> {
    eprintln!("[wgpro] Checking remaining upgrades for individual --force retry...");
    let list_res = runner.run_captured(&build_upgrade_list_spec())?;
    let rows = parse_winget_table(&list_res.stdout);
    if rows.is_empty() {
        return Ok(0);
    }
    let mut final_code = 0;
    for row in rows {
        eprintln!("[wgpro] Retrying {} ({}) with --force...", row.name, row.id);
        let single = UpdateOptions {
            target: UpdateTarget::Package(row.id),
            mode: UpdateMode::Force,
            silent: true,
            allow_reboot: opts.allow_reboot,
        };
        let code = runner.run_streaming(&build_upgrade_spec(&single))?;
        if code != 0 {
            final_code = code;
        }
    }
    Ok(final_code)
}

fn force_reinstall_upgrade(
    package: &str,
    opts: &UpdateOptions,
    prior_code: i32,
    runner: &dyn ProcessRunner,
) -> Result<i32, String> {
    eprintln!("[wgpro] Force upgrade exited {prior_code}; falling back to winget install --force...");
    let inst = InstallOptions {
        package: package.into(),
        mode: InstallMode::Force,
        exact: true,
        silent: opts.silent || opts.mode == UpdateMode::Force,
        scope: None,
        version: None,
    };
    runner.run_streaming(&build_install_spec(&inst))
}
