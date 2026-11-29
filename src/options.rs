use super::*;

#[derive(Args)]
pub(crate) struct Options {
  #[arg(long)]
  pub(crate) config: Option<PathBuf>,
  #[arg(long)]
  pub(crate) dry_run: bool,
  #[arg(long)]
  pub(crate) prune: bool,
  #[arg(long, short)]
  pub(crate) verbose: bool,
}
