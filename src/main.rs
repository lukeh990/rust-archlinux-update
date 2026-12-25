/*
    Rust Arch Linux Updater
    Copyright (C) 2024 Luke Harding <luke@lukeh990.io>
    This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
    This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more details.
    You should have received a copy of the GNU General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

/*
    main.rs
    This file contains the primary logic of the application
*/

use std::{env, error};

use colored::{ColoredString, Colorize};

use wrappers::pacman;

use crate::wrappers::paru;

mod shell_commands;
mod wrappers;

#[derive(Debug, Clone)]
struct RunOptions {
    pub help: bool,
    pub update: bool,
    pub paru: bool,
}

fn main() {
    println!("{}", copyright_notice());

    match get_run_options() {
        Ok(options) => {
            if options.help {
                print_help_text();
                return;
            }

            if options.update {
                update(options.paru);
                return;
            }

            print_help_text();
        }
        Err(e) => {
            error_println("Failed to detect arguments.");
            eprintln!("{}", e);
        }
    }
}

fn get_run_options() -> Result<RunOptions, Box<dyn error::Error>> {
    let mut args = env::args();

    // Remove unneeded first entry
    if args.next().is_none() {
        return Err("No args found".into());
    }

    let args: Vec<String> = args.collect();

    let blank_options = RunOptions {
        help: false,
        update: false,
        paru: false,
    };

    let mut options = blank_options.clone();

    if args.is_empty() {
        return Ok(blank_options);
    }

    for arg in args {
        if arg[..2].eq("--") {
            let flag = &arg[2..];
            if flag.eq("help") {
                options.help = true;
            } else {
                return Ok(blank_options);
            }
        } else if arg[..1].eq("-") {
            let mut selected: Vec<&str> = arg[1..].split("").collect();

            selected.retain_mut(|x| !x.is_empty());

            for selected_option in selected {
                match selected_option {
                    "h" => options.help = true,
                    "u" => options.update = true,
                    "p" => options.paru = true,
                    _ => return Ok(blank_options),
                }
            }
        } else {
            return Ok(blank_options);
        }
    }

    Ok(options)
}

fn print_help_text() {
    println!(
        "rust-archlinux-updater [OPTIONS]\n\n\
    Options:\n\
    -h, --help | Show this help message\n\
    -u         | preform a regular update\n\
    -p         | Use paru to update the AUR packages on your system"
    );
}

fn update(paru: bool) {
    if let Err(e) = pacman::check() {
        error_println(e.to_string());
        return;
    } else {
        notice_println("Pacman is installed")
    }

    if paru {
        if let Err(e) = paru::check() {
            error_println(e.to_string());
            return;
        } else {
            notice_println("Paru is installed")
        }
    }

    println!();

    notice_println("Running pacman update");
    if let Err(e) = pacman::update_all() {
        error_println(e.to_string());
        return;
    }

    if paru {
        notice_println("Updating AUR with paru");
        if let Err(e) = paru::update_aur() {
            error_println(e.to_string());
            return;
        }
    }

    notice_println("Getting orphaned packages");
    let result = match pacman::get_unused() {
        Ok(result) => result,
        Err(e) => {
            error_println(e.to_string());
            return;
        }
    };

    if result.is_empty() {
        println!("No Orphaned Packages Found.")
    } else if let Err(e) = pacman::remove_unused(result) {
        error_println(e.to_string());
        return;
    }

    notice_println("Clearing Cache");
    if let Err(e) = pacman::clean_cache() {
        error_println(e.to_string());
        return;
    }

    notice_println("\nUpdate process complete!");
}

fn copyright_notice() -> ColoredString {
    "Rust Arch Linux Updater Copyright (C) 2024 Luke Harding <luke@lukeh990.net>\
    \nThis program comes with ABSOLUTELY NO WARRANTY\
    \nThis is free software, and you are welcome to redistribute it under certain conditions\n"
        .italic()
}

pub fn error_println(msg: impl Into<String>) {
    eprintln!("{}", msg.into().red().bold())
}

pub fn notice_println(msg: impl Into<String>) {
    println!("{}", msg.into().green().bold())
}
