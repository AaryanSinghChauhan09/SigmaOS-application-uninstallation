// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-uninstall — remove an application and its integration.
//!
//! usage: sigmaos-uninstall [options] <app-id>
//!   app-id may be "firefox" or "firefox.desktop"
//!
//! Options:
//!   --purge-config     also remove ~/.config|share|cache/<app>
//!   --remove-package   also remove the owning package via pacman/apt/rpm
//!   --dry-run          show what would be removed
//!   --yes              skip confirmation

use std::process::ExitCode;

use application_uninstallation::ApplicationUninstaller;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-uninstall: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-uninstall [options] <app-id>\n\
         \n\
         options:\n\
         \x20 --purge-config      remove user config/data dirs\n\
         \x20 --remove-package    remove owning package via system PM\n\
         \x20 --dry-run           list what would be removed\n\
         \x20 --yes               skip confirmation";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() -> ExitCode {
    let mut purge_config = false;
    let mut remove_pkg = false;
    let mut dry_run = false;
    let mut yes = false;
    let mut app_id: Option<String> = None;

    for a in std::env::args().skip(1) {
        match a.as_str() {
            "-h" | "--help" => help(),
            "--purge-config" => purge_config = true,
            "--remove-package" => remove_pkg = true,
            "--dry-run" => dry_run = true,
            "--yes" | "-y" => yes = true,
            _ if a.starts_with('-') => {
                eprintln!("sigmaos-uninstall: unknown option {a}");
                return ExitCode::FAILURE;
            }
            _ => {
                if app_id.is_some() {
                    eprintln!("sigmaos-uninstall: multiple app ids given");
                    return ExitCode::FAILURE;
                }
                app_id = Some(a);
            }
        }
    }
    let Some(app_id) = app_id else { usage() };

    let u = ApplicationUninstaller::new();

    if dry_run {
        let desktops = u.find_desktop_files(&app_id);
        let icons = u.find_icons(&app_id);
        println!("would remove {} desktop file(s):", desktops.len());
        for f in &desktops {
            println!("  {}", f.display());
        }
        println!("would remove {} icon file(s):", icons.len());
        for f in icons.iter().take(20) {
            println!("  {}", f.display());
        }
        if icons.len() > 20 {
            println!("  ... and {} more", icons.len() - 20);
        }
        if purge_config {
            println!("would purge user config/data dirs");
        }
        if remove_pkg {
            println!(
                "would attempt package removal via {}",
                u.detect_pm().map(|p| p.name()).unwrap_or("no PM")
            );
        }
        return ExitCode::SUCCESS;
    }

    if !yes {
        eprint!("Remove {app_id} and its desktop integration? [y/N] ");
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        if std::io::stdin().read_line(&mut line).is_err()
            || !matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes")
        {
            println!("aborted");
            return ExitCode::SUCCESS;
        }
    }

    match u.uninstall(&app_id, purge_config, remove_pkg) {
        Ok(rep) => {
            println!("removed {} desktop file(s)", rep.desktop_files.len());
            println!("removed {} icon file(s)", rep.icons.len());
            println!("removed {} config dir(s)", rep.config_dirs.len());
            if let Some(pkg) = &rep.package_removed {
                println!("removed package: {pkg}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}
