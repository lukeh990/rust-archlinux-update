/*
    Rust Arch Linux Updater
    Copyright (C) 2024 Luke Harding <luke@lukeh990.io>
    This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
    This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more details.
    You should have received a copy of the GNU General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

/*
    wrappers/paru.rs
    This module provides a wrapper to make working with paru much easier.
*/

use std::{error, fmt, result};
use std::fmt::Formatter;
use std::path::Path;
use std::process::ExitStatus;

use crate::shell_commands;

type Result<T> = result::Result<T, Box<dyn error::Error>>;

#[derive(Debug, Clone)]
enum ParuError {
    NotInstalled,
    ExitCode(i32),
    Other(&'static str),
}

impl fmt::Display for ParuError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let out = match self {
            ParuError::NotInstalled => "Paru not installed.".to_string(),
            ParuError::ExitCode(code) => format!("Paru exited with an exit code: {}", code),
            ParuError::Other(msg) => msg.to_string(),
        };

        write!(f, "ParuError: {}", out)
    }
}

impl error::Error for ParuError {}

pub fn check() -> Result<()> {
    let out = shell_commands::execute_quiet("which", ["paru"])?;

    let path = if out.status.success() {
        let mut stdout = out.stdout;
        stdout.pop(); // Remove \n from stdout

        String::from_utf8(stdout)?
    } else {
        String::from("/usr/bin/paru")
    };

    let path = Path::new(&path);

    if !path.exists() {
        return Err(ParuError::NotInstalled.into());
    }

    Ok(())
}

pub fn update_aur() -> Result<()> {
    let exit_status = shell_commands::execute_in_sh("paru -Sua")?;

    check_exit_code(exit_status)
}

fn check_exit_code(exit_status: ExitStatus) -> Result<()> {
    if !exit_status.success() {
        let exit_code = match exit_status.code() {
            Some(exit_code) => exit_code,
            None => return Err(ParuError::Other("No Exit Code Found").into()),
        };

        return Err(ParuError::ExitCode(exit_code).into());
    }

    Ok(())
}
