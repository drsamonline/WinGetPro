use std::fmt;

use crate::model::{
    InstallMode, InstallOptions, OutputFormat, SearchOptions, UninstallMode, UninstallOptions,
    UpdateMode, UpdateOptions, UpdateTarget,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinAction {
    List,
    Add { package: String, blocking: bool },
    Remove { package: String },
    Reset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Interactive,
    Help,
    Version,
    Doctor,
    SourceRepair,
    Search(SearchOptions),
    Install(InstallOptions),
    Uninstall(UninstallOptions),
    Update(UpdateOptions),
    Upgrades { format: OutputFormat },
    List { query: Option<String>, format: OutputFormat },
    Show(String),
    Pin(PinAction),
    Export { path: String, include_versions: bool },
    Import { path: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    MissingOperand(String),
    InvalidFlag(String),
    InvalidValue { flag: String, value: String },
    UnknownCommand(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOperand(msg) => write!(f, "Missing operand: {msg}"),
            Self::InvalidFlag(flag) => write!(f, "Unknown or unexpected flag: {flag}"),
            Self::InvalidValue { flag, value } => write!(f, "Invalid value '{value}' for {flag}"),
            Self::UnknownCommand(cmd) => write!(f, "Unknown command '{cmd}'. Run `wgpro --help`."),
        }
    }
}

pub fn parse_args(args: &[String]) -> Result<Action, CliError> {
    let Some(cmd) = args.first() else {
        return Ok(Action::Interactive);
    };
    let rest = &args[1..];
    match cmd.to_ascii_lowercase().as_str() {
        "-h" | "--help" | "help" | "/?" => Ok(Action::Help),
        "-v" | "--version" | "version" => Ok(Action::Version),
        "doctor" | "check" => Ok(Action::Doctor),
        "source-repair" | "repair-sources" => Ok(Action::SourceRepair),
        "search" | "find" | "s" => parse_search(rest),
        "install" | "add" | "i" => parse_install(rest, InstallMode::Standard),
        "force-install" | "fi" => parse_install(rest, InstallMode::Force),
        "uninstall" | "remove" | "rm" | "u" => parse_uninstall(rest, UninstallMode::Standard),
        "force-uninstall" | "fu" => parse_uninstall(rest, UninstallMode::Force),
        "update" | "upgrade" | "update-all" | "upgrade-all" | "up" => {
            parse_update(rest, UpdateMode::Standard)
        }
        "force-update" | "force-upgrade" | "fup" => parse_update(rest, UpdateMode::Force),
        "upgrades" => Ok(Action::Upgrades { format: parse_upgrades_format(rest)? }),
        "list" | "ls" | "installed" => parse_list(rest),
        "show" | "info" => Ok(Action::Show(require_single_target(rest, "show <package>")?)),
        "pin" => parse_pin(rest),
        "export" => parse_export(rest),
        "import" => Ok(Action::Import { path: require_single_target(rest, "import <file.json>")? }),
        other => Err(CliError::UnknownCommand(other.to_string())),
    }
}

fn validate_token(raw: &str) -> Result<String, CliError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains(['\0', '\r', '\n']) {
        return Err(CliError::MissingOperand("empty or control-char argument".into()));
    }
    Ok(trimmed.to_string())
}

fn next_flag_value(args: &[String], idx: &mut usize, flag: &str) -> Result<String, CliError> {
    *idx += 1;
    let val = args
        .get(*idx)
        .ok_or_else(|| CliError::MissingOperand(format!("expected value after {flag}")))?;
    validate_token(val)
}

fn parse_search(args: &[String]) -> Result<Action, CliError> {
    let mut query_parts = Vec::new();
    let mut opts = SearchOptions {
        query: String::new(),
        exact: false,
        source: None,
        count: None,
        format: OutputFormat::Table,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-e" | "--exact" => opts.exact = true,
            "--json" => opts.format = OutputFormat::Json,
            "-s" | "--source" => opts.source = Some(next_flag_value(args, &mut i, "--source")?),
            "-n" | "--count" => {
                let raw = next_flag_value(args, &mut i, "--count")?;
                opts.count = Some(raw.parse::<u32>().map_err(|_| CliError::InvalidValue {
                    flag: "--count".into(),
                    value: raw,
                })?);
            }
            arg if arg.starts_with('-') => return Err(CliError::InvalidFlag(arg.into())),
            arg => query_parts.push(validate_token(arg)?),
        }
        i += 1;
    }
    if query_parts.is_empty() {
        return Err(CliError::MissingOperand("search <query>".into()));
    }
    opts.query = query_parts.join(" ");
    Ok(Action::Search(opts))
}

fn parse_install(args: &[String], default_mode: InstallMode) -> Result<Action, CliError> {
    let mut pkg_parts = Vec::new();
    let mut opts = InstallOptions {
        package: String::new(),
        mode: default_mode,
        exact: false,
        silent: false,
        scope: None,
        version: None,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-f" | "--force" => opts.mode = InstallMode::Force,
            "-e" | "--exact" => opts.exact = true,
            "-h" | "--silent" => opts.silent = true,
            "--scope" => {
                let val = next_flag_value(args, &mut i, "--scope")?;
                if !matches!(val.as_str(), "user" | "machine") {
                    return Err(CliError::InvalidValue {
                        flag: "--scope".into(),
                        value: val,
                    });
                }
                opts.scope = Some(val);
            }
            "-v" | "--version" => opts.version = Some(next_flag_value(args, &mut i, "--version")?),
            arg if arg.starts_with('-') => return Err(CliError::InvalidFlag(arg.into())),
            arg => pkg_parts.push(validate_token(arg)?),
        }
        i += 1;
    }
    if pkg_parts.is_empty() {
        return Err(CliError::MissingOperand("install <package>".into()));
    }
    opts.package = pkg_parts.join(" ");
    Ok(Action::Install(opts))
}

fn parse_uninstall(args: &[String], default_mode: UninstallMode) -> Result<Action, CliError> {
    let mut pkg_parts = Vec::new();
    let mut opts = UninstallOptions {
        package: String::new(),
        mode: default_mode,
        exact: false,
        silent: false,
        purge: false,
        all_versions: false,
    };
    for arg in args {
        match arg.as_str() {
            "-f" | "--force" => opts.mode = UninstallMode::Force,
            "-e" | "--exact" => opts.exact = true,
            "-h" | "--silent" => opts.silent = true,
            "--purge" => opts.purge = true,
            "--all" | "--all-versions" => opts.all_versions = true,
            flag if flag.starts_with('-') => return Err(CliError::InvalidFlag(flag.into())),
            val => pkg_parts.push(validate_token(val)?),
        }
    }
    if pkg_parts.is_empty() {
        return Err(CliError::MissingOperand("uninstall <package>".into()));
    }
    opts.package = pkg_parts.join(" ");
    Ok(Action::Uninstall(opts))
}

fn parse_update(args: &[String], default_mode: UpdateMode) -> Result<Action, CliError> {
    let mut target_parts = Vec::new();
    let mut opts = UpdateOptions {
        target: UpdateTarget::All,
        mode: default_mode,
        silent: false,
        allow_reboot: false,
    };
    for arg in args {
        match arg.as_str() {
            "-f" | "--force" => opts.mode = UpdateMode::Force,
            "-h" | "--silent" => opts.silent = true,
            "--allow-reboot" => opts.allow_reboot = true,
            "--all" => opts.target = UpdateTarget::All,
            flag if flag.starts_with('-') => return Err(CliError::InvalidFlag(flag.into())),
            val => target_parts.push(validate_token(val)?),
        }
    }
    if !target_parts.is_empty() {
        let joined = target_parts.join(" ");
        if !joined.eq_ignore_ascii_case("all") {
            opts.target = UpdateTarget::Package(joined);
        }
    }
    Ok(Action::Update(opts))
}

fn take_optional_query(args: &[String]) -> Result<Option<String>, CliError> {
    let mut parts = Vec::new();
    for arg in args {
        if arg.starts_with('-') {
            return Err(CliError::InvalidFlag(arg.clone()));
        }
        parts.push(validate_token(arg)?);
    }
    Ok(if parts.is_empty() { None } else { Some(parts.join(" ")) })
}

fn require_single_target(args: &[String], usage: &str) -> Result<String, CliError> {
    take_optional_query(args)?.ok_or_else(|| CliError::MissingOperand(usage.into()))
}

fn parse_upgrades_format(args: &[String]) -> Result<OutputFormat, CliError> {
    let mut format = OutputFormat::Table;
    for arg in args {
        match arg.as_str() {
            "--json" => format = OutputFormat::Json,
            other => return Err(CliError::InvalidFlag(other.into())),
        }
    }
    Ok(format)
}

fn parse_list(args: &[String]) -> Result<Action, CliError> {
    let mut format = OutputFormat::Table;
    let mut parts = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--json" => format = OutputFormat::Json,
            flag if flag.starts_with('-') => return Err(CliError::InvalidFlag(flag.into())),
            val => parts.push(validate_token(val)?),
        }
    }
    let query = if parts.is_empty() { None } else { Some(parts.join(" ")) };
    Ok(Action::List { query, format })
}

fn parse_pin(args: &[String]) -> Result<Action, CliError> {
    let Some(sub) = args.first() else {
        return Ok(Action::Pin(PinAction::List));
    };
    let rest = &args[1..];
    match sub.to_ascii_lowercase().as_str() {
        "list" => Ok(Action::Pin(PinAction::List)),
        "reset" => Ok(Action::Pin(PinAction::Reset)),
        "add" => {
            let mut blocking = false;
            let mut parts = Vec::new();
            for arg in rest {
                if arg == "--blocking" {
                    blocking = true;
                } else if arg.starts_with('-') {
                    return Err(CliError::InvalidFlag(arg.clone()));
                } else {
                    parts.push(validate_token(arg)?);
                }
            }
            if parts.is_empty() {
                return Err(CliError::MissingOperand("pin add <package>".into()));
            }
            Ok(Action::Pin(PinAction::Add { package: parts.join(" "), blocking }))
        }
        "remove" | "rm" => Ok(Action::Pin(PinAction::Remove {
            package: require_single_target(rest, "pin remove <package>")?,
        })),
        other => Err(CliError::UnknownCommand(format!("pin {other}"))),
    }
}

fn parse_export(args: &[String]) -> Result<Action, CliError> {
    let mut include_versions = false;
    let mut parts = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--include-versions" => include_versions = true,
            flag if flag.starts_with('-') => return Err(CliError::InvalidFlag(flag.into())),
            val => parts.push(validate_token(val)?),
        }
    }
    if parts.is_empty() {
        return Err(CliError::MissingOperand("export <file.json>".into()));
    }
    Ok(Action::Export { path: parts.join(" "), include_versions })
}

pub fn help_text() -> &'static str {
    "\
WinGetPro (wgpro) v1.1.0 — Fast Rust Helper for WinGet (Zero Runtime Dependencies)

USAGE:
  wgpro                              Launch interactive menu
  wgpro search <query> [flags]       Search packages (aliases: find, s)
  wgpro install <pkg> [flags]        Install app (aliases: add, i)
  wgpro force-install <pkg> [flags]  Force install silently + auto machine-scope retry (fi)
  wgpro uninstall <pkg> [flags]      Uninstall app (aliases: remove, rm, u)
  wgpro force-uninstall <pkg>        Force uninstall + purge + MSI GUID registry fallback (fu)
  wgpro update-all [flags]           Update all apps incl. unknown versions (up, update)
  wgpro force-update [pkg|all]       Force update all + individual retry for stubborn apps (fup)
  wgpro upgrades [--json]            List upgradable packages cleanly
  wgpro list [query] [--json]        List installed apps (ls)
  wgpro show <pkg>                   Show package metadata (info)
  wgpro pin <list|add|remove|reset>  Pin packages against auto-updates (--blocking)
  wgpro export <file.json>           Export installed packages bundle (--include-versions)
  wgpro import <file.json>           Import/install packages from WinGet JSON bundle
  wgpro source-repair                Reset & update WinGet sources cleanly
  wgpro doctor                       Verify winget CLI & sources

FLAGS:
  -e, --exact                        Exact match on query/ID
  -f, --force                        Enable force mode on install/uninstall/update
  -h, --silent                       Request silent installer UI
  -s, --source <winget|msstore>      Filter source
  -n, --count <N>                    Max search results
      --scope <user|machine>         Override installer scope
  -v, --version <ver>                Target exact version
      --purge                        Delete portable package directory on uninstall
      --all-versions                 Uninstall all versions
      --allow-reboot                 Allow reboot if updater requires it
      --json                         Structured JSON output (search, list, upgrades)
"
}
