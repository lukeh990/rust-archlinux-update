/*
    Rust Arch Linux Updater
    Copyright (C) 2024 Luke Harding <luke@lukeh990.io>
    This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
    This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more details.
    You should have received a copy of the GNU General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

/*
    wrappers/pacman.rs
    This module provides a wrapper to make working with Pacman much easier.
*/

use std::{error, fmt, result};
use std::fmt::Formatter;
use std::path::Path;
use std::process::ExitStatus;

use crate::shell_commands;

type Result<T> = result::Result<T, Box<dyn error::Error>>;

#[derive(Debug, Clone)]
enum PacmanError {
    NotInstalled,
    ExitCode(i32),
    Other(&'static str),
}

impl fmt::Display for PacmanError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let out = match self {
            PacmanError::NotInstalled => "Pacman not installed.".to_string(),
            PacmanError::ExitCode(code) => format!("Pacman exited with an exit code: {}", code),
            PacmanError::Other(msg) => msg.to_string(),
        };

        write!(f, "PacmanError: {}", out)
    }
}

impl error::Error for PacmanError {}

pub fn check() -> Result<()> {
    let out = shell_commands::execute_quiet("which", ["pacman"])?;

    let path = if out.status.success() {
        let mut stdout = out.stdout;
        stdout.pop(); // Remove \n from stdout

        String::from_utf8(stdout)?
    } else {
        String::from("/usr/bin/pacman")
    };

    let path = Path::new(&path);

    if !path.exists() {
        return Err(PacmanError::NotInstalled.into());
    }

    Ok(())
}

pub fn update_all() -> Result<()> {
    let exit_status = shell_commands::execute_in_sh("sudo pacman -Syu")?;

    check_exit_code(exit_status)
}

pub fn get_unused() -> Result<Vec<String>> {
    let out = shell_commands::execute_quiet("pacman", ["-Qtdq"])?;

    let result = String::from_utf8(out.stdout)?;

    let pkgs_to_remove: Vec<String> = result.lines().map(|x| x.to_string()).collect();

    Ok(pkgs_to_remove)
}

pub fn remove_unused(packages: Vec<String>) -> Result<()> {
    let package_string = packages.join(" ");
    let command = format!("sudo pacman -Rns {}", package_string);

    let exit_status = shell_commands::execute_in_sh(command)?;

    check_exit_code(exit_status)
}

pub fn clean_cache() -> Result<()> {
    let exit_status = shell_commands::execute_in_sh("sudo pacman -Scc")?;

    check_exit_code(exit_status)
}

fn check_exit_code(exit_status: ExitStatus) -> Result<()> {
    if !exit_status.success() {
        let exit_code = match exit_status.code() {
            Some(exit_code) => exit_code,
            None => return Err(PacmanError::Other("No Exit Code Found").into()),
        };

        return Err(PacmanError::ExitCode(exit_code).into());
    }

    Ok(())
}
