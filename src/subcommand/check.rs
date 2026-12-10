use super::*;

pub(crate) fn run(config: &Config, options: &Options) -> Result {
  let plan = Plan::new(config, options, false);

  let mut failures = 0usize;

  for item in &plan.items {
    match item {
      Ok(actions) => {
        for action in actions {
          action.print(true);
        }

        if actions.iter().any(Action::changes) {
          failures += 1;
        }
      }
      Err(error) => {
        print_error(error);
        failures += 1;
      }
    }
  }

  ensure!(
    failures == 0,
    error::Check {
      failures,
      total: plan.items.len(),
    }
  );

  Ok(())
}
