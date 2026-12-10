use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(display("{failures} of {total} items failed"))]
  Apply { failures: usize, total: usize },
  #[snafu(display("{failures} of {total} items need attention"))]
  Check { failures: usize, total: usize },
  #[snafu(display("failed to clean `{}`", path.display()))]
  Clean { path: PathBuf, source: io::Error },
  #[snafu(display("failed to canonicalize config `{}`", path.display()))]
  ConfigCanonicalize { path: PathBuf, source: io::Error },
  #[snafu(display("config path has no parent"))]
  ConfigParent,
  #[snafu(display("failed to parse config `{}`", path.display()))]
  ConfigParse {
    path: PathBuf,
    source: toml::de::Error,
  },
  #[snafu(display("failed to read config `{}`", path.display()))]
  ConfigRead { path: PathBuf, source: io::Error },
  #[snafu(display("failed to create directory `{}`", path.display()))]
  CreateDirectory { path: PathBuf, source: io::Error },
  #[snafu(display("failed to create directory `{}`: {status}", path.display()))]
  CreateDirectoryStatus {
    path: PathBuf,
    status: directory::Status,
  },
  #[snafu(display("failed to determine home directory"))]
  HomeDir,
  #[snafu(display("failed to link `{}`", path.display()))]
  Link { path: PathBuf, source: io::Error },
  #[snafu(display("failed to link `{}`: {status}", path.display()))]
  LinkStatus { path: PathBuf, status: Status },
  #[snafu(display("failed to remove `{}`", path.display()))]
  Remove { path: PathBuf, source: io::Error },
  #[snafu(display("failed to run `{command}`"))]
  Run { command: String, source: io::Error },
  #[snafu(display("failed to run `{command}`: {status}"))]
  RunStatus { command: String, status: ExitStatus },
}
