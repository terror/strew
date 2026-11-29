use super::*;

pub(crate) fn run(config: &Config, options: &Options) -> Result {
  let plan = Plan::new(config, options, true);

  let total = plan.items.len();

  let failures = plan
    .items
    .into_iter()
    .map(|item| {
      item.and_then(|actions| {
        actions
          .iter()
          .try_for_each(|action| perform(action, &config.base, options))
      })
    })
    .filter_map(Result::err)
    .inspect(print_error)
    .count();

  if failures > 0 {
    bail!("{failures} of {total} items failed");
  }

  Ok(())
}

fn perform(action: &Action, base: &Path, options: &Options) -> Result {
  if !action.changes() {
    if options.verbose {
      action.print(options.dry_run);
    }

    return Ok(());
  }

  if options.dry_run {
    action.print(options.dry_run);
    return Ok(());
  }

  if let Action::Run(_) = action {
    action.print(options.dry_run);
    return action.execute(base);
  }

  action.execute(base)?;

  action.print(options.dry_run);

  Ok(())
}
