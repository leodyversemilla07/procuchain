use std::collections::BTreeMap;

use laravel::numeric::Decimal;
use laravel::time::Dates;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::Procurement;

#[derive(Clone, Debug, Serialize)]
pub struct ReportFilters {
    pub filter_type: String,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub query: Option<String>,
    pub status: Option<String>,
    pub stage: Option<String>,
    pub mode: Option<String>,
    pub category: Option<String>,
}

pub async fn generate(filters: &ReportFilters) -> laravel::Result<Value> {
    let records = matching_procurements(filters).await?;
    let data = records.iter().map(procurement_payload).collect::<Vec<_>>();
    let (summary, time_series) = summarize(&records, &filters.filter_type);

    Ok(json!({
        "success": true,
        "report_generated_at": laravel::now().format("%Y-%m-%dT%H:%M:%SZ"),
        "parameters": filters,
        "filters": filters,
        "summary": summary,
        "time_series": time_series,
        "data": data,
    }))
}

pub async fn search(filters: &ReportFilters) -> laravel::Result<Value> {
    let results = matching_procurements(filters)
        .await?
        .iter()
        .map(procurement_payload)
        .collect::<Vec<_>>();

    Ok(json!({
        "success": true,
        "query": filters.query,
        "filters": filters,
        "total": results.len(),
        "results": results,
    }))
}

pub async fn csv(filters: &ReportFilters) -> laravel::Result<String> {
    let records = matching_procurements(filters).await?;
    if records.is_empty() {
        return Ok(String::new());
    }

    let mut output = String::from("ID,Title,Status,Stage,Mode,Category,ABC Amount,Created At\n");

    for procurement in records {
        let date = created_date(&procurement);
        let fields = [
            procurement.pr_number,
            procurement.title,
            procurement.current_status.unwrap_or_default(),
            procurement.current_stage.unwrap_or_default(),
            procurement.procurement_mode,
            procurement.category,
            procurement.abc_amount.to_string(),
            date,
        ];
        output.push_str(&fields.iter().map(|field| csv_cell(field)).collect::<Vec<_>>().join(","));
        output.push('\n');
    }

    Ok(output)
}

pub fn pdf(report: &Value) -> Vec<u8> {
    let summary = &report["summary"];
    let mut lines = vec![
        "PROCUREMENT REPORT".to_owned(),
        format!("Generated: {}", report["report_generated_at"].as_str().unwrap_or("")),
        format!("Total procurements: {}", summary["total_count"]),
        format!("Total ABC amount: PHP {}", summary["total_abc_amount"]),
        format!(
            "Unique stages: {}",
            summary["by_stage"].as_object().map_or(0, |values| values.len())
        ),
        format!(
            "Procurement modes: {}",
            summary["by_mode"].as_object().map_or(0, |values| values.len())
        ),
        String::new(),
        "DISTRIBUTION BY STATUS".to_owned(),
    ];
    append_distribution(&mut lines, &summary["by_status"]);
    lines.push(String::new());
    lines.push("DISTRIBUTION BY PROCUREMENT MODE".to_owned());
    append_distribution(&mut lines, &summary["by_mode"]);
    lines.push(String::new());
    lines.push("PR NUMBER | TITLE | STATUS | STAGE | MODE | ABC AMOUNT".to_owned());

    if let Some(records) = report["data"].as_array() {
        for record in records {
            lines.push(format!(
                "{} | {} | {} | {} | {} | {}",
                record["id"].as_str().unwrap_or("N/A"),
                record["title"].as_str().unwrap_or("N/A"),
                record["current_status"].as_str().unwrap_or("N/A"),
                record["stage"].as_str().unwrap_or("N/A"),
                record["mode"].as_str().unwrap_or("N/A"),
                record["abc_amount"].as_str().unwrap_or("0"),
            ));
        }
    }

    let lines = lines
        .into_iter()
        .flat_map(|line| wrap_pdf_line(&line, 100))
        .collect::<Vec<_>>();
    let pages = lines.chunks(48).collect::<Vec<_>>();
    let page_count = pages.len().max(1);
    let font_id = 3 + page_count * 2;
    let mut objects = vec![String::new(); font_id + 1];
    objects[1] = "<< /Type /Catalog /Pages 2 0 R >>".to_owned();
    objects[2] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        (0..page_count)
            .map(|index| format!("{} 0 R", 3 + index * 2))
            .collect::<Vec<_>>()
            .join(" "),
        page_count,
    );
    objects[font_id] = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned();

    for (index, page_lines) in pages.iter().enumerate() {
        let page_id = 3 + index * 2;
        let content_id = page_id + 1;
        let mut content = String::from("BT\n/F1 9 Tf\n50 750 Td\n12 TL\n");
        for line in *page_lines {
            content.push('(');
            content.push_str(&escape_pdf_text(line));
            content.push_str(") Tj\nT*\n");
        }
        content.push_str("ET");
        objects[page_id] = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 {font_id} 0 R >> >> /Contents {content_id} 0 R >>"
        );
        objects[content_id] = format!("<< /Length {} >>\nstream\n{}\nendstream", content.len(), content,);
    }

    let mut document = String::from("%PDF-1.4\n");
    let mut offsets = vec![0usize];
    for (index, object) in objects.iter().enumerate().skip(1) {
        offsets.push(document.len());
        document.push_str(&format!("{index} 0 obj\n{object}\nendobj\n"));
    }
    let xref_offset = document.len();
    document.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len()));
    for offset in offsets.iter().skip(1) {
        document.push_str(&format!("{offset:010} 00000 n \n"));
    }
    document.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF",
        objects.len(),
    ));

    document.into_bytes()
}

fn append_distribution(lines: &mut Vec<String>, distribution: &Value) {
    if let Some(distribution) = distribution.as_object() {
        if distribution.is_empty() {
            lines.push("No data available".to_owned());
        } else {
            for (label, count) in distribution {
                lines.push(format!("{}: {count}", label.replace('_', " ")));
            }
        }
    }
}

fn wrap_pdf_line(line: &str, width: usize) -> Vec<String> {
    if line.is_empty() {
        return vec![String::new()];
    }

    let mut wrapped = Vec::new();
    let mut current = String::new();
    for word in line.split_whitespace() {
        if !current.is_empty() && current.len() + word.len() + 1 > width {
            wrapped.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        wrapped.push(current);
    }
    wrapped
}

fn escape_pdf_text(text: &str) -> String {
    text.chars()
        .map(|character| match character {
            '(' => "\\(".to_owned(),
            ')' => "\\)".to_owned(),
            '\\' => "\\\\".to_owned(),
            character if character.is_ascii() && !character.is_control() => character.to_string(),
            _ => "?".to_owned(),
        })
        .collect()
}

async fn matching_procurements(filters: &ReportFilters) -> laravel::Result<Vec<Procurement>> {
    let records = Procurement::query()
        .filter(Procurement::is_active.eq(true))
        .order_by(Procurement::initiated_at.desc())
        .order_by(Procurement::id.desc())
        .get()
        .await?;

    Ok(records
        .into_iter()
        .filter(|procurement| matches_filters(procurement, filters))
        .collect())
}

fn matches_filters(procurement: &Procurement, filters: &ReportFilters) -> bool {
    if let Some(query) = filters.query.as_deref().filter(|query| !query.is_empty()) {
        let query = query.to_lowercase();
        let searchable = format!(
            "{} {} {}",
            procurement.pr_number,
            procurement.title,
            procurement.description.as_deref().unwrap_or_default()
        )
        .to_lowercase();
        if !matches_query(&query, &searchable) {
            return false;
        }
    }

    if filters
        .status
        .as_deref()
        .filter(|value| *value != "all")
        .is_some_and(|value| procurement.current_status.as_deref() != Some(value))
    {
        return false;
    }
    if filters
        .stage
        .as_deref()
        .filter(|value| *value != "all")
        .is_some_and(|value| procurement.current_stage.as_deref() != Some(value))
    {
        return false;
    }
    if filters
        .mode
        .as_deref()
        .filter(|value| *value != "all")
        .is_some_and(|value| procurement.procurement_mode != value)
    {
        return false;
    }
    if filters
        .category
        .as_deref()
        .filter(|value| *value != "all")
        .is_some_and(|value| procurement.category != value)
    {
        return false;
    }

    let date = created_date(procurement);
    if filters.date_from.as_deref().is_some_and(|from| date.as_str() < from) {
        return false;
    }
    if filters.date_to.as_deref().is_some_and(|to| date.as_str() > to) {
        return false;
    }

    true
}

fn matches_query(query: &str, searchable: &str) -> bool {
    if searchable.contains(query) {
        return true;
    }

    let query_words = query.split_whitespace().collect::<Vec<_>>();
    let text_words = searchable.split_whitespace().collect::<Vec<_>>();
    query_words.iter().any(|query_word| {
        text_words
            .iter()
            .any(|text_word| similarity_percent(query_word, text_word) >= 60)
    })
}

fn similarity_percent(left: &str, right: &str) -> usize {
    let left = left.chars().collect::<Vec<_>>();
    let right = right.chars().collect::<Vec<_>>();
    let longest = left.len().max(right.len());
    if longest == 0 {
        return 100;
    }

    let mut previous = (0..=right.len()).collect::<Vec<_>>();
    let mut current = vec![0; right.len() + 1];
    for (left_index, left_char) in left.iter().enumerate() {
        current[0] = left_index + 1;
        for (right_index, right_char) in right.iter().enumerate() {
            current[right_index + 1] = (previous[right_index + 1] + 1)
                .min(current[right_index] + 1)
                .min(previous[right_index] + if left_char == right_char { 0 } else { 1 });
        }
        std::mem::swap(&mut previous, &mut current);
    }

    (longest - previous[right.len()]) * 100 / longest
}

fn summarize(records: &[Procurement], filter_type: &str) -> (Value, Vec<Value>) {
    let mut by_status = BTreeMap::<String, u64>::new();
    let mut by_stage = BTreeMap::<String, u64>::new();
    let mut by_mode = BTreeMap::<String, u64>::new();
    let mut by_category = BTreeMap::<String, u64>::new();
    let mut total_abc_amount = Decimal::from(0);
    let mut daily_counts = BTreeMap::<String, u64>::new();
    let mut monthly_counts = BTreeMap::<String, u64>::new();

    for procurement in records {
        increment(
            &mut by_status,
            procurement.current_status.as_deref().unwrap_or("unknown"),
        );
        increment(&mut by_stage, procurement.current_stage.as_deref().unwrap_or("unknown"));
        increment(&mut by_mode, &procurement.procurement_mode);
        increment(&mut by_category, &procurement.category);
        total_abc_amount = &total_abc_amount + &procurement.abc_amount;

        let date = created_date(procurement);
        let month = date.get(..7).unwrap_or(&date);
        increment(&mut daily_counts, &date);
        increment(&mut monthly_counts, month);
    }

    let time_series = match filter_type {
        "year" | "quarter" => monthly_counts
            .into_iter()
            .map(|(month, count)| json!({ "month": month, "count": count }))
            .collect(),
        _ => daily_counts
            .into_iter()
            .map(|(date, count)| json!({ "date": date, "count": count }))
            .collect(),
    };
    let summary = json!({
        "total_count": records.len(),
        "by_status": by_status,
        "by_stage": by_stage,
        "by_mode": by_mode,
        "by_category": by_category,
        "total_abc_amount": total_abc_amount.to_string(),
    });

    (summary, time_series)
}

fn procurement_payload(procurement: &Procurement) -> Value {
    json!({
        "id": procurement.pr_number,
        "pr_number": procurement.pr_number,
        "title": procurement.title,
        "description": procurement.description,
        "current_status": procurement.current_status,
        "stage": procurement.current_stage,
        "mode": procurement.procurement_mode,
        "category": procurement.category,
        "abc_amount": procurement.abc_amount.to_string(),
        "created_at": created_date(procurement),
    })
}

fn created_date(procurement: &Procurement) -> String {
    procurement
        .initiated_at
        .as_ref()
        .map(|timestamp| timestamp.format("%Y-%m-%d"))
        .unwrap_or_else(|| procurement.created_at.format("%Y-%m-%d"))
}

fn increment(counts: &mut BTreeMap<String, u64>, key: &str) {
    *counts.entry(key.to_owned()).or_default() += 1;
}

fn csv_cell(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}
