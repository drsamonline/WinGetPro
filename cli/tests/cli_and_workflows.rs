use std::cell::RefCell;

use wgpro::cli::{parse_args, Action, CliError};
use wgpro::command_spec::{
    build_install_spec, build_search_spec, build_uninstall_spec, build_upgrade_spec,
};
use wgpro::model::{
    CommandSpec, ExecResult, InstallMode, InstallOptions, SearchOptions, UninstallMode,
    UninstallOptions, UpdateMode, UpdateOptions, UpdateTarget,
};
use wgpro::parser::{
    looks_like_exact_id, package_rows_to_json, parse_msi_guid, parse_reg_msi_matches,
    parse_winget_table,
};
use wgpro::runner::ProcessRunner;
use wgpro::workflow::execute_action;

struct FakeRunner {
    invocations: RefCell<Vec<CommandSpec>>,
    scripted_results: RefCell<Vec<ExecResult>>,
}

impl FakeRunner {
    fn with_results(results: Vec<ExecResult>) -> Self {
        Self {
            invocations: RefCell::new(Vec::new()),
            scripted_results: RefCell::new(results),
        }
    }

    fn next_result(&self) -> ExecResult {
        let mut queue = self.scripted_results.borrow_mut();
        if queue.is_empty() {
            ExecResult::ok("")
        } else {
            queue.remove(0)
        }
    }
}

impl ProcessRunner for FakeRunner {
    fn run_streaming(&self, spec: &CommandSpec) -> Result<i32, String> {
        self.invocations.borrow_mut().push(spec.clone());
        Ok(self.next_result().exit_code)
    }

    fn run_captured(&self, spec: &CommandSpec) -> Result<ExecResult, String> {
        self.invocations.borrow_mut().push(spec.clone());
        Ok(self.next_result())
    }
}

#[test]
fn parses_all_required_commands_and_aliases() {
    assert!(matches!(parse_args(&[]).unwrap(), Action::Interactive));

    let s = parse_args(&["search".into(), "neovim".into(), "-e".into()]).unwrap();
    assert!(matches!(s, Action::Search(o) if o.query == "neovim" && o.exact));

    let fi = parse_args(&["force-install".into(), "Git.Git".into()]).unwrap();
    assert!(matches!(fi, Action::Install(o) if o.package == "Git.Git" && o.mode == InstallMode::Force));

    let fu = parse_args(&["fu".into(), "Eassos.DiskGenius".into()]).unwrap();
    assert!(matches!(fu, Action::Uninstall(o) if o.package == "Eassos.DiskGenius" && o.mode == UninstallMode::Force));

    let ua = parse_args(&["update-all".into()]).unwrap();
    assert!(matches!(ua, Action::Update(o) if o.target == UpdateTarget::All && o.mode == UpdateMode::Standard));

    let fua = parse_args(&["force-update".into()]).unwrap();
    assert!(matches!(fua, Action::Update(o) if o.target == UpdateTarget::All && o.mode == UpdateMode::Force));

    let err = parse_args(&["install".into()]).unwrap_err();
    assert!(matches!(err, CliError::MissingOperand(_)));
}

#[test]
fn builds_exact_winget_specs_with_agreements_and_force_flags() {
    let search = build_search_spec(&SearchOptions {
        query: "7zip".into(),
        exact: true,
        source: Some("winget".into()),
        count: Some(10),
        format: wgpro::model::OutputFormat::Table,
    });
    assert_eq!(search.program, "winget.exe");
    assert!(search.args.contains(&"search".to_string()));
    assert!(search.args.contains(&"--exact".to_string()));
    assert!(search.args.contains(&"--accept-source-agreements".to_string()));

    let finst = build_install_spec(&InstallOptions {
        package: "7zip.7zip".into(),
        mode: InstallMode::Force,
        exact: false,
        silent: false,
        scope: None,
        version: None,
    });
    assert!(finst.args.contains(&"--id".to_string()));
    assert!(finst.args.contains(&"--force".to_string()));
    assert!(finst.args.contains(&"--silent".to_string()));
    assert!(finst.args.contains(&"--accept-package-agreements".to_string()));

    let funinst = build_uninstall_spec(&UninstallOptions {
        package: "7zip.7zip".into(),
        mode: UninstallMode::Force,
        exact: false,
        silent: false,
        purge: false,
        all_versions: false,
    });
    assert!(funinst.args.contains(&"--force".to_string()));
    assert!(funinst.args.contains(&"--all-versions".to_string()));
    assert!(funinst.args.contains(&"--purge".to_string()));

    let fup = build_upgrade_spec(&UpdateOptions {
        target: UpdateTarget::All,
        mode: UpdateMode::Force,
        silent: false,
        allow_reboot: false,
    });
    assert!(fup.args.contains(&"--all".to_string()));
    assert!(fup.args.contains(&"--include-unknown".to_string()));
    assert!(fup.args.contains(&"--force".to_string()));
}

#[test]
fn parses_real_winget_table_with_spaces_and_unknown_versions() {
    let sample = "\
- \r\
Name                                                        Id                          Version          Available        Source\n\
--------------------------------------------------------------------------------------------------------------------------------\n\
DiskGenius V6.2.0                                           Eassos.DiskGenius           Unknown          6.3.0            winget\n\
Microsoft Visual C++ 2010  x86 Redistributable - 10.0.40219 Microsoft.VCRedist.2010.x86 Unknown          10.0.40219       winget\n\
4 upgrades available.\n";

    let rows = parse_winget_table(sample);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].id, "Eassos.DiskGenius");
    assert_eq!(rows[0].version, "Unknown");
    assert_eq!(rows[0].available, "6.3.0");
    assert_eq!(rows[1].id, "Microsoft.VCRedist.2010.x86");
}

#[test]
fn validates_msi_guids_strictly_at_boundary() {
    assert_eq!(
        parse_msi_guid("{23170F69-40C1-2702-2409-000001000000}").as_deref(),
        Some("{23170F69-40C1-2702-2409-000001000000}")
    );
    assert!(parse_msi_guid("{bad-guid}").is_none());
    assert!(parse_msi_guid("{23170F69-40C1-2702-2409-000001000000} & calc").is_none());
    assert!(looks_like_exact_id("Microsoft.Office"));
    assert!(!looks_like_exact_id("firefox"));

    let reg_out = "\
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{23170F69-40C1-2702-2409-000001000000}\n\
    DisplayName    REG_SZ    7-Zip 24.09 (x64)\n\
    UninstallString    REG_EXPAND_SZ    MsiExec.exe /X{23170F69-40C1-2702-2409-000001000000}\n";
    let hits = parse_reg_msi_matches(reg_out, "7-zip");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].1, "{23170F69-40C1-2702-2409-000001000000}");
}

#[test]
fn force_update_all_retries_remaining_packages_individually() {
    let remaining_table = "\
Name       Id                Version Available Source\n\
-----------------------------------------------------\n\
DiskGenius Eassos.DiskGenius Unknown 6.3.0     winget\n";
    let runner = FakeRunner::with_results(vec![
        ExecResult::fail(1, ""),                // 1. bulk winget upgrade --all --force returns partial failure
        ExecResult::ok(remaining_table),        // 2. winget upgrade --include-unknown lists stubborn app
        ExecResult::ok(""),                     // 3. individual retry --id Eassos.DiskGenius --force succeeds
    ]);
    let code = execute_action(
        Action::Update(UpdateOptions {
            target: UpdateTarget::All,
            mode: UpdateMode::Force,
            silent: true,
            allow_reboot: false,
        }),
        &runner,
    )
    .unwrap();

    assert_eq!(code, 0);
    let calls = runner.invocations.borrow();
    assert_eq!(calls.len(), 3);
    assert!(calls[2].args.contains(&"Eassos.DiskGenius".to_string()));
    assert!(calls[2].args.contains(&"--force".to_string()));
}

#[test]
fn force_uninstall_falls_back_to_validated_msi_guid_when_winget_fails() {
    let reg_hit = "\
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{11111111-2222-3333-4444-555555555555}\n\
    DisplayName    REG_SZ    BrokenApp 1.0\n";
    let runner = FakeRunner::with_results(vec![
        ExecResult::fail(-1978335212, ""), // 1. winget uninstall --force fails
        ExecResult::ok(reg_hit),          // 2. reg query HKLM Uninstall matches MSI GUID
        ExecResult::ok(""),               // 3. reg query WOW6432Node Uninstall
        ExecResult::ok(""),               // 4. reg query HKCU Uninstall
        ExecResult::ok(""),               // 5. msiexec /x {GUID} /qn /norestart succeeds
    ]);
    let code = execute_action(
        Action::Uninstall(UninstallOptions {
            package: "BrokenApp".into(),
            mode: UninstallMode::Force,
            exact: false,
            silent: true,
            purge: true,
            all_versions: true,
        }),
        &runner,
    )
    .unwrap();

    assert_eq!(code, 0);
    let calls = runner.invocations.borrow();
    assert_eq!(calls.len(), 5);
    assert_eq!(calls[4].program, "msiexec.exe");
    assert_eq!(
        calls[4].args,
        vec!["/x", "{11111111-2222-3333-4444-555555555555}", "/qn", "/norestart"]
    );
}

#[test]
fn force_install_retries_with_machine_scope_after_initial_failure() {
    let runner = FakeRunner::with_results(vec![
        ExecResult::fail(-1978335189, ""), // user-scope elevation restriction failure
        ExecResult::ok(""),
    ]);
    let code = execute_action(
        Action::Install(InstallOptions {
            package: "MartinStorsjo.LLVM-MinGW.UCRT".into(),
            mode: InstallMode::Force,
            exact: false,
            silent: true,
            scope: None,
            version: None,
        }),
        &runner,
    )
    .unwrap();

    assert_eq!(code, 0);
    let calls = runner.invocations.borrow();
    assert_eq!(calls.len(), 2);
    assert!(!calls[0].args.contains(&"--scope".to_string()));
    assert!(calls[1].args.contains(&"--scope".to_string()));
    assert!(calls[1].args.contains(&"machine".to_string()));
}

#[test]
fn rejects_control_characters_and_invalid_scopes() {
    assert!(parse_args(&["search".into(), "foo\nbar".into()]).is_err());
    assert!(parse_args(&["install".into(), "7zip.7zip".into(), "--scope".into(), "global".into()]).is_err());
    assert!(parse_args(&["search".into(), "zig".into(), "--count".into(), "abc".into()]).is_err());
}

#[test]
fn force_uninstall_refuses_ambiguous_or_short_msi_fallback_matches() {
    let ambiguous_reg = "\
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{11111111-2222-3333-4444-555555555555}\n\
    DisplayName    REG_SZ    Demo App Alpha\n\
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}\n\
    DisplayName    REG_SZ    Demo App Beta\n";
    let runner = FakeRunner::with_results(vec![
        ExecResult::fail(-1978335212, ""),
        ExecResult::ok(ambiguous_reg),
    ]);
    let err = execute_action(
        Action::Uninstall(UninstallOptions {
            package: "Demo".into(),
            mode: UninstallMode::Force,
            exact: false,
            silent: true,
            purge: true,
            all_versions: true,
        }),
        &runner,
    )
    .unwrap_err();

    assert!(err.contains("Ambiguous"));
    // 1 failed winget + 3 registry hive scans, never spawns msiexec
    assert_eq!(runner.invocations.borrow().len(), 4);

    // Very short suffix like "Company.UI" must not match random "UI" MSI installers
    let short_runner = FakeRunner::with_results(vec![ExecResult::fail(1, "")]);
    let code = execute_action(
        Action::Uninstall(UninstallOptions {
            package: "Acme.UI".into(),
            mode: UninstallMode::Force,
            exact: false,
            silent: true,
            purge: true,
            all_versions: true,
        }),
        &short_runner,
    )
    .unwrap();
    assert_eq!(code, 1);
    let bad_cli = short_runner.invocations.borrow().len();
    assert_eq!(bad_cli, 1);
}

#[test]
fn parses_pin_export_import_upgrades_and_source_repair_commands() {
    use wgpro::cli::PinAction;
    use wgpro::model::OutputFormat;

    let up = parse_args(&["upgrades".into(), "--json".into()]).unwrap();
    assert!(matches!(up, Action::Upgrades { format: OutputFormat::Json }));

    let srch = parse_args(&["search".into(), "7zip".into(), "--json".into()]).unwrap();
    assert!(matches!(srch, Action::Search(o) if o.format == OutputFormat::Json));

    let pin_add = parse_args(&["pin".into(), "add".into(), "Microsoft.Office".into(), "--blocking".into()]).unwrap();
    assert!(matches!(
        pin_add,
        Action::Pin(PinAction::Add { ref package, blocking: true }) if package == "Microsoft.Office"
    ));

    let pin_rm = parse_args(&["pin".into(), "remove".into(), "Microsoft.Office".into()]).unwrap();
    assert!(matches!(pin_rm, Action::Pin(PinAction::Remove { ref package }) if package == "Microsoft.Office"));

    let exp = parse_args(&["export".into(), "apps.json".into(), "--include-versions".into()]).unwrap();
    assert!(matches!(exp, Action::Export { ref path, include_versions: true } if path == "apps.json"));

    let imp = parse_args(&["import".into(), "apps.json".into()]).unwrap();
    assert!(matches!(imp, Action::Import { ref path } if path == "apps.json"));

    let repair = parse_args(&["source-repair".into()]).unwrap();
    assert!(matches!(repair, Action::SourceRepair));
}

#[test]
fn formats_package_rows_as_valid_escaped_json() {
    let sample = "\
Name                 Id                  Version Available Source\n\
-----------------------------------------------------------------\n\
Foo \"Bar\" \\ App      Acme.FooBar         1.0.0   2.0.0     winget\n";
    let rows = parse_winget_table(sample);
    let json = package_rows_to_json(&rows);
    assert!(json.starts_with('[') && json.ends_with(']'));
    assert!(json.contains(r#"Foo \"Bar\" \\ App"#));
    assert!(json.contains(r#""id":"Acme.FooBar""#));
    assert!(json.contains(r#""available":"2.0.0""#));
}

#[test]
fn executes_source_repair_two_steps_via_runner() {
    let runner = FakeRunner::with_results(vec![ExecResult::ok(""), ExecResult::ok("")]);
    let code = execute_action(Action::SourceRepair, &runner).unwrap();
    assert_eq!(code, 0);
    let calls = runner.invocations.borrow();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].args, vec!["source", "reset", "--force"]);
    assert_eq!(calls[1].args, vec!["source", "update"]);
}
