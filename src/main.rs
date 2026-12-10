use {
  action::Action,
  anstyle::{AnsiColor, Style},
  arguments::Arguments,
  clap::{Args, Parser},
  config::{Config, Shell},
  error::Error,
  link::Status,
  options::Options,
  plan::Plan,
  serde::Deserialize,
  snafu::{ErrorCompat, OptionExt, ResultExt, Snafu, ensure},
  std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::{self, Display, Formatter},
    fs, io,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::{self, Command, ExitStatus},
  },
  subcommand::Subcommand,
};

#[cfg(test)]
use tempfile::TempDir;

mod action;
mod apply;
mod arguments;
mod config;
mod directory;
mod error;
mod link;
mod options;
mod plan;
mod subcommand;

type Result<T = (), E = Error> = std::result::Result<T, E>;

fn print_error(error: &Error) {
  let style = AnsiColor::Red.on_default().bold();

  let message = error
    .iter_chain()
    .map(ToString::to_string)
    .collect::<Vec<String>>()
    .join(": ");

  anstream::eprintln!("{style}error{style:#}: {message}");
}

fn main() {
  if let Err(error) = Arguments::parse().run() {
    print_error(&error);
    process::exit(1);
  }
}
