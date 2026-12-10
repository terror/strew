use super::*;

pub(crate) struct Plan<'a> {
  directories: BTreeSet<&'a Path>,
  pub(crate) items: Vec<Result<Vec<Action<'a>>>>,
  removed: BTreeSet<PathBuf>,
}

impl<'a> Plan<'a> {
  fn clean(
    &mut self,
    directory: &Path,
    config: &Config,
    options: &Options,
  ) -> Result<Vec<Action<'a>>> {
    let entries = match fs::read_dir(directory) {
      Ok(entries) => entries,
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        return Ok(Vec::new());
      }
      Err(error) => {
        return Err(error).context(error::Clean { path: directory });
      }
    };

    let mut paths = entries
      .map(|entry| entry.map(|entry| entry.path()))
      .collect::<io::Result<Vec<PathBuf>>>()
      .context(error::Clean { path: directory })?;

    paths.sort();

    let mut removals = Vec::new();

    for path in paths {
      if !path.is_symlink() {
        continue;
      }

      let stale = if path
        .try_exists()
        .context(error::Clean { path: directory })?
      {
        options.prune && !config.link.contains_key(&path)
      } else {
        true
      };

      if !stale {
        continue;
      }

      let destination = directory
        .join(fs::read_link(&path).context(error::Clean { path: directory })?);

      if destination.starts_with(&config.base) {
        removals.push(path);
      }
    }

    self.removed.extend(removals.iter().cloned());

    Ok(removals.into_iter().map(Action::Remove).collect())
  }

  fn create(&mut self, path: &'a Path) -> Result<Action<'a>> {
    let status = if self.removed.contains(path) {
      directory::Status::Missing
    } else {
      directory::status(path).context(error::CreateDirectory { path })?
    };

    match status {
      directory::Status::Exists => Ok(Action::Exists(path)),
      directory::Status::Missing => {
        self.directories.insert(path);
        Ok(Action::CreateDirectory(path))
      }
      directory::Status::Occupied => error::CreateDirectoryStatus {
        path,
        status: directory::Status::Occupied,
      }
      .fail(),
    }
  }

  fn link(&self, target: &'a Path, source: &'a Path) -> Result<Action<'a>> {
    let status = match link::status(target, source)
      .context(error::Link { path: target })?
    {
      Status::Mismatch(_) if self.removed.contains(target) => Status::Missing,
      Status::Missing
        if self
          .directories
          .iter()
          .any(|directory| directory.starts_with(target)) =>
      {
        Status::Occupied
      }
      status => status,
    };

    match status {
      Status::Linked => Ok(Action::Linked(target)),
      Status::Missing => Ok(Action::CreateLink { source, target }),
      status => error::LinkStatus {
        path: target,
        status,
      }
      .fail(),
    }
  }

  pub(crate) fn new(
    config: &'a Config,
    options: &Options,
    shell: bool,
  ) -> Self {
    let mut plan = Self {
      directories: BTreeSet::new(),
      items: Vec::new(),
      removed: BTreeSet::new(),
    };

    for directory in &config.clean {
      let item = plan.clean(directory, config, options);
      plan.items.push(item);
    }

    for path in &config.create {
      let item = plan.create(path).map(|action| vec![action]);
      plan.items.push(item);
    }

    for (target, source) in &config.link {
      let item = plan.link(target, source).map(|action| vec![action]);
      plan.items.push(item);
    }

    if shell {
      plan.items.extend(
        config
          .shell
          .iter()
          .map(|shell| Ok(vec![Action::Run(shell)])),
      );
    }

    plan
  }
}
