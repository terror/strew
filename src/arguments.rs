use super::*;

#[derive(Parser)]
#[command(version)]
pub(crate) struct Arguments {
  #[arg(long)]
  config: Option<PathBuf>,
  #[arg(long)]
  dry_run: bool,
  #[arg(long)]
  prune: bool,
  #[arg(long, short)]
  verbose: bool,
  #[command(subcommand)]
  subcommand: Option<Subcommand>,
}

impl Arguments {
  pub(crate) fn run(self) -> Result {
    let home = env::home_dir().context("failed to determine home directory")?;

    let path = match self.config {
      Some(path) => path,
      None if Path::new("strew.toml").exists() => "strew.toml".into(),
      None => home.join(".config/strew/config.toml"),
    };

    let config = Config::load(&path, &home)?;

    match self.subcommand {
      Some(subcommand) => subcommand.run(&config, self.prune),
      None => apply::run(&config, self.dry_run, self.prune, self.verbose),
    }
  }
}
