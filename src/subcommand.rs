use super::*;

mod check;

#[derive(Parser)]
pub(crate) enum Subcommand {
  Check,
}

impl Subcommand {
  pub(crate) fn run(self, config: &Config, prune: bool) -> Result {
    match self {
      Self::Check => check::run(config, prune),
    }
  }
}
