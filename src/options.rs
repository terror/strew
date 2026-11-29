use super::*;

#[derive(Args, Clone, Copy)]
pub(crate) struct Options {
  #[arg(long)]
  pub(crate) dry_run: bool,
  #[arg(long)]
  pub(crate) prune: bool,
  #[arg(long, short)]
  pub(crate) verbose: bool,
}
