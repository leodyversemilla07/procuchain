use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::models::{IntegrityViolationLog, IntegrityViolationLogPolicy, User};
use crate::services::{integrity_repairs, multichain::MultiChain};

#[laravel::input]
#[validate(authenticated)]
pub struct RepairPr {
    #[validate(required, max_length(16))]
    pr_number: String,
}

pub async fn repair_pr(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Valid(form): Valid<RepairPr>,
) -> laravel::Result<Redirect> {
    actor.authorize(IntegrityViolationLogPolicy::repair, ()).await?;
    if !valid_pr_number(&form.pr_number) {
        return Err(InvalidInput::new().with("pr_number", "Enter a valid PR number.").into());
    }

    let outcome = integrity_repairs::restore_pr(&form.pr_number, &actor.name, &multichain).await?;
    let redirect = Redirect::back();

    Ok(if outcome.restored {
        redirect.with("status", outcome.message)
    } else {
        redirect.with("error", outcome.message)
    })
}

fn valid_pr_number(value: &str) -> bool {
    let parts: Vec<_> = value.split('-').collect();
    matches!(parts.as_slice(), ["PR", year, number] if digits(year, 4) && digits(number, 3))
        || matches!(parts.as_slice(), ["PR", year, number, suffix] if digits(year, 4) && digits(number, 3) && digits(suffix, 4))
}

fn digits(value: &str, count: usize) -> bool {
    value.len() == count && value.bytes().all(|byte| byte.is_ascii_digit())
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    actor.authorize(IntegrityViolationLogPolicy::repair, ()).await?;

    let violation = IntegrityViolationLog::find_or_fail(id).await?;
    let outcome = integrity_repairs::restore_violation(violation, &actor.name, &multichain).await?;
    let redirect = Redirect::back();

    Ok(if outcome.restored {
        redirect.with("status", outcome.message)
    } else {
        redirect.with("error", outcome.message)
    })
}
