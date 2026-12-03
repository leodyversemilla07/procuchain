use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::Value;

use crate::models::{ReportsPolicy, User};
use crate::services::reports::{self, ReportFilters};

#[laravel::input]
#[validate(authenticated)]
pub struct ReportRequest {
    #[validate(one_of("month", "year", "quarter", "date_range"))]
    pub filter_type: Option<String>,
    #[validate(min_value(1), max_value(12))]
    pub month: Option<u32>,
    #[validate(min_value(2000), max_value(2100))]
    pub year: Option<i32>,
    #[validate(min_value(1), max_value(4))]
    pub quarter: Option<u32>,
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    #[validate(max_length(255))]
    pub query: Option<String>,
    #[validate(max_length(100))]
    pub status: Option<String>,
    #[validate(max_length(100))]
    pub stage: Option<String>,
    #[validate(max_length(100))]
    pub mode: Option<String>,
    #[validate(max_length(100))]
    pub category: Option<String>,
    #[validate(one_of("json", "csv", "pdf"))]
    pub format: Option<String>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(ReportsPolicy::view, ()).await?;

    Ok(inertia::render(
        "reports/index",
        props! { now => laravel::now().format("%Y-%m-%dT%H:%M:%SZ") },
    ))
}

pub async fn generate(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ReportRequest>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(ReportsPolicy::generate, ()).await?;
    let filters = report_filters(&input)?;

    Ok(Json(reports::generate(&filters).await?))
}

pub async fn export(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ReportRequest>,
) -> laravel::Result<Download> {
    actor.authorize(ReportsPolicy::export, ()).await?;
    let format = input.format.as_deref().or_abort(422)?;
    let filters = report_filters(&input)?;

    match format {
        "csv" => Ok(Download::new("procurement-report.csv", reports::csv(&filters).await?)),
        "json" => {
            let report = reports::generate(&filters).await?;
            Ok(Download::new(
                "procurement-report.json",
                serde_json::to_string_pretty(&report)?,
            ))
        }
        "pdf" => {
            let report = reports::generate(&filters).await?;
            Ok(Download::new("procurement-report.pdf", reports::pdf(&report)))
        }
        _ => unreachable!("Report export format is validated"),
    }
}

pub async fn search(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ReportRequest>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(ReportsPolicy::view, ()).await?;
    if input.query.as_deref().map(str::trim).unwrap_or_default().is_empty() {
        laravel::validation::invalid!(query => "Enter a search query.");
    }

    let filters = report_filters(&input)?;
    Ok(Json(reports::search(&filters).await?))
}

fn report_filters(input: &ReportRequest) -> laravel::Result<ReportFilters> {
    let filter_type = input.filter_type.as_deref().unwrap_or("date_range");
    let (date_from, date_to) = match filter_type {
        "month" => match (input.month, input.year) {
            (Some(month), Some(year)) => {
                let last_day = days_in_month(year, month);
                (
                    Some(format!("{year:04}-{month:02}-01")),
                    Some(format!("{year:04}-{month:02}-{last_day:02}")),
                )
            }
            _ => (None, None),
        },
        "year" => input
            .year
            .map(|year| (Some(format!("{year:04}-01-01")), Some(format!("{year:04}-12-31"))))
            .unwrap_or((None, None)),
        "quarter" => match (input.quarter, input.year) {
            (Some(quarter), Some(year)) => {
                let first_month = (quarter - 1) * 3 + 1;
                let last_month = first_month + 2;
                let last_day = days_in_month(year, last_month);
                (
                    Some(format!("{year:04}-{first_month:02}-01")),
                    Some(format!("{year:04}-{last_month:02}-{last_day:02}")),
                )
            }
            _ => (None, None),
        },
        "date_range" => {
            if let (Some(from), Some(to)) = (&input.date_from, &input.date_to)
                && to < from
            {
                laravel::validation::invalid!(date_to => "The end date must be on or after the start date.");
            }
            (
                input.date_from.map(|date| date.to_string()),
                input.date_to.map(|date| date.to_string()),
            )
        }
        _ => laravel::validation::invalid!(filter_type => "Choose a supported report date filter."),
    };

    Ok(ReportFilters {
        filter_type: filter_type.to_owned(),
        date_from,
        date_to,
        query: input.query.clone(),
        status: input.status.clone(),
        stage: input.stage.clone(),
        mode: input.mode.clone(),
        category: input.category.clone(),
    })
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
