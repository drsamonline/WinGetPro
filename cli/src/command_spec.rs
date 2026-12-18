use crate::cli::PinAction;
use crate::model::{
    CommandSpec, InstallMode, InstallOptions, SearchOptions, UninstallMode, UninstallOptions,
    UpdateMode, UpdateOptions, UpdateTarget,
};
use crate::parser::looks_like_exact_id;

fn push_package_selector(args: &mut Vec<String>, package: &str, exact: bool) {
    if looks_like_exact_id(package) {
        args.push("--id".into());
        args.push(package.into());
        args.push("--exact".into());
    } else {
        args.push(package.into());
        if exact {
            args.push("--exact".into());
        }
    }
}

pub fn build_search_spec(opts: &SearchOptions) -> CommandSpec {
    let mut args = vec!["search".into(), opts.query.clone()];
    if opts.exact {
        args.push("--exact".into());
    }
    if let Some(src) = &opts.source {
        args.push("--source".into());
        args.push(src.clone());
    }
    if let Some(count) = opts.count {
        args.push("--count".into());
        args.push(count.to_string());
    }
    args.push("--accept-source-agreements".into());
    CommandSpec::new("winget.exe", args)
}

pub fn build_install_spec(opts: &InstallOptions) -> CommandSpec {
    let mut args = vec!["install".into()];
    push_package_selector(&mut args, &opts.package, opts.exact);
    if opts.mode == InstallMode::Force {
        args.push("--force".into());
        args.push("--silent".into());
    } else if opts.silent {
        args.push("--silent".into());
    }
    if let Some(scope) = &opts.scope {
        args.push("--scope".into());
        args.push(scope.clone());
    }
    if let Some(ver) = &opts.version {
        args.push("--version".into());
        args.push(ver.clone());
    }
    args.push("--accept-package-agreements".into());
    args.push("--accept-source-agreements".into());
    CommandSpec::new("winget.exe", args)
}

pub fn build_uninstall_spec(opts: &UninstallOptions) -> CommandSpec {
    let mut args = vec!["uninstall".into()];
    push_package_selector(&mut args, &opts.package, opts.exact);
    if opts.mode == UninstallMode::Force {
        args.push("--force".into());
        args.push("--all-versions".into());
        args.push("--purge".into());
        args.push("--silent".into());
    } else {
        if opts.silent {
            args.push("--silent".into());
        }
        if opts.purge {
            args.push("--purge".into());
        }
        if opts.all_versions {
            args.push("--all-versions".into());
        }
    }
    args.push("--accept-source-agreements".into());
    CommandSpec::new("winget.exe", args)
}

pub fn build_upgrade_spec(opts: &UpdateOptions) -> CommandSpec {
    let mut args = vec!["upgrade".into()];
    match &opts.target {
        UpdateTarget::All => args.push("--all".into()),
        UpdateTarget::Package(pkg) => push_package_selector(&mut args, pkg, true),
    }
    args.push("--include-unknown".into());
    if opts.mode == UpdateMode::Force {
        args.push("--force".into());
        args.push("--silent".into());
    } else if opts.silent {
        args.push("--silent".into());
    }
    if opts.allow_reboot {
        args.push("--allow-reboot".into());
    }
    args.push("--accept-package-agreements".into());
    args.push("--accept-source-agreements".into());
    CommandSpec::new("winget.exe", args)
}

pub fn build_upgrade_list_spec() -> CommandSpec {
    CommandSpec::new(
        "winget.exe",
        vec![
            "upgrade".into(),
            "--include-unknown".into(),
            "--accept-source-agreements".into(),
        ],
    )
}

pub fn build_list_spec(query: Option<&str>) -> CommandSpec {
    let mut args = vec!["list".into()];
    if let Some(q) = query {
        args.push(q.into());
    }
    args.push("--accept-source-agreements".into());
    CommandSpec::new("winget.exe", args)
}

pub fn build_show_spec(package: &str) -> CommandSpec {
    let mut args = vec!["show".into()];
    push_package_selector(&mut args, package, false);
    args.push("--accept-source-agreements".into());
    CommandSpec::new("winget.exe", args)
}

pub fn build_msi_uninstall_spec(validated_guid: &str) -> CommandSpec {
    CommandSpec::new(
        "msiexec.exe",
        vec![
            "/x".into(),
            validated_guid.into(),
            "/qn".into(),
            "/norestart".into(),
        ],
    )
}

pub fn build_pin_spec(pin: &PinAction) -> CommandSpec {
    let mut args = vec!["pin".into()];
    match pin {
        PinAction::List => args.push("list".into()),
        PinAction::Reset => {
            args.push("reset".into());
            args.push("--force".into());
        }
        PinAction::Add { package, blocking } => {
            args.push("add".into());
            push_package_selector(&mut args, package, true);
            if *blocking {
                args.push("--blocking".into());
            }
        }
        PinAction::Remove { package } => {
            args.push("remove".into());
            push_package_selector(&mut args, package, true);
        }
    }
    args.push("--accept-source-agreements".into());
    CommandSpec::new("winget.exe", args)
}

pub fn build_export_spec(path: &str, include_versions: bool) -> CommandSpec {
    let mut args = vec!["export".into(), "-o".into(), path.into()];
    if include_versions {
        args.push("--include-versions".into());
    }
    args.push("--accept-source-agreements".into());
    CommandSpec::new("winget.exe", args)
}

pub fn build_import_spec(path: &str) -> CommandSpec {
    CommandSpec::new(
        "winget.exe",
        vec![
            "import".into(),
            "-i".into(),
            path.into(),
            "--ignore-unavailable".into(),
            "--accept-package-agreements".into(),
            "--accept-source-agreements".into(),
        ],
    )
}

pub fn build_source_repair_specs() -> [CommandSpec; 2] {
    [
        CommandSpec::new("winget.exe", vec!["source".into(), "reset".into(), "--force".into()]),
        CommandSpec::new("winget.exe", vec!["source".into(), "update".into()]),
    ]
}
