use std::sync::LazyLock;

use serde_json::{Value, json};

use crate::models::{ProcurementWorkflowConfig, StageDocumentConfig};

static WORKFLOWS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../http/handlers/workflow-defaults.json"))
        .expect("PHP workflow defaults must be valid JSON")
});

static DOCUMENTS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../http/handlers/document-types.json"))
        .expect("PHP document types must be valid JSON")
});

#[derive(Clone, Copy)]
pub struct ProcurementPhase {
    pub key: &'static str,
    pub slug: &'static str,
    pub display_name: &'static str,
}

pub fn phase_for_stage(stage: &str) -> ProcurementPhase {
    match stage {
        "procurement_initiation" | "pre_procurement_conference" | "bidding_documents" | "request_for_quotation" => {
            ProcurementPhase {
                key: "pre_procurement",
                slug: "pre-procurement",
                display_name: "Pre-Procurement",
            }
        }
        "notice_of_award"
        | "performance_bond_contract_and_po"
        | "notice_to_proceed"
        | "monitoring"
        | "completion"
        | "completed" => ProcurementPhase {
            key: "post_procurement",
            slug: "post-procurement",
            display_name: "Post-Procurement",
        },
        _ => ProcurementPhase {
            key: "procurement",
            slug: "procurement",
            display_name: "Procurement",
        },
    }
}

pub fn phase_from_key(key: &str) -> ProcurementPhase {
    match key {
        "pre_procurement" | "pre-procurement" => ProcurementPhase {
            key: "pre_procurement",
            slug: "pre-procurement",
            display_name: "Pre-Procurement",
        },
        "post_procurement" | "post-procurement" => ProcurementPhase {
            key: "post_procurement",
            slug: "post-procurement",
            display_name: "Post-Procurement",
        },
        _ => ProcurementPhase {
            key: "procurement",
            slug: "procurement",
            display_name: "Procurement",
        },
    }
}

pub fn defaults() -> &'static [Value] {
    &WORKFLOWS
}

pub fn document_types() -> &'static [Value] {
    &DOCUMENTS
}

pub fn mode_definition(mode_value: &str) -> Option<&'static Value> {
    WORKFLOWS.iter().find(|workflow| workflow["mode"] == mode_value)
}

pub fn stage_definition(mode_value: &str, stage_id: &str) -> Option<&'static Value> {
    mode_definition(mode_value)?["stages"]
        .as_array()?
        .iter()
        .find(|item| item["id"] == stage_id)
}

pub fn stage_values(mode_value: &str) -> Vec<String> {
    mode_definition(mode_value)
        .and_then(|value| value["stages"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|stage| stage["id"].as_str().map(str::to_owned))
        .collect()
}

pub fn default_stage_values(mode_value: &str) -> Vec<String> {
    mode_definition(mode_value)
        .and_then(|value| value["stages"].as_array())
        .into_iter()
        .flatten()
        .filter(|stage| stage["optional"] != true)
        .filter_map(|stage| stage["id"].as_str().map(str::to_owned))
        .collect()
}

pub fn default_optional_stage_values(mode_value: &str) -> Vec<String> {
    mode_definition(mode_value)
        .and_then(|value| value["stages"].as_array())
        .into_iter()
        .flatten()
        .filter(|stage| stage["optional"] == true)
        .filter_map(|stage| stage["id"].as_str().map(str::to_owned))
        .collect()
}

pub fn default_document_values(mode_value: &str, stage_id: &str, optional: bool) -> Vec<String> {
    let key = if optional {
        "optional_documents"
    } else {
        "required_documents"
    };
    stage_definition(mode_value, stage_id)
        .and_then(|stage| stage[key].as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

pub fn document_is_known(document: &str) -> bool {
    DOCUMENTS.iter().any(|item| item["value"] == document)
}

pub async fn active_workflows() -> laravel::Result<Vec<Value>> {
    let configs = ProcurementWorkflowConfig::query()
        .filter(ProcurementWorkflowConfig::is_active.eq(true))
        .get()
        .await?;
    let document_configs = StageDocumentConfig::query()
        .filter(StageDocumentConfig::is_active.eq(true))
        .get()
        .await?;

    let mut workflows = WORKFLOWS.clone();
    for workflow in &mut workflows {
        let mode = workflow["mode"].as_str().unwrap_or_default().to_owned();
        if let Some(config) = configs.iter().find(|config| config.procurement_mode == mode) {
            let selected = string_values(&config.stages);
            let optional = config.optional_stages.as_ref().map(string_values).unwrap_or_default();
            let mut stages = Vec::new();
            for id in selected {
                if let Some(mut stage) = stage_definition(&mode, &id).cloned() {
                    stage["optional"] = json!(optional.contains(&id));
                    stages.push(stage);
                }
            }
            workflow["stages"] = json!(stages);
        }
        if let Some(stages) = workflow["stages"].as_array_mut() {
            for item in stages {
                let stage_id = item["id"].as_str().unwrap_or_default();
                if let Some(config) = document_configs
                    .iter()
                    .find(|config| config.procurement_mode == mode && config.stage == stage_id)
                {
                    item["required_documents"] = config.required_documents.clone();
                    item["optional_documents"] = config.optional_documents.clone().unwrap_or(json!([]));
                    let mut names = Vec::new();
                    for value in string_values(&config.required_documents).into_iter().chain(
                        config
                            .optional_documents
                            .as_ref()
                            .map(string_values)
                            .unwrap_or_default(),
                    ) {
                        if let Some(name) = DOCUMENTS
                            .iter()
                            .find(|doc| doc["value"] == value)
                            .and_then(|doc| doc["display_name"].as_str())
                        {
                            names.push(name.to_owned());
                        } else {
                            names.push(value.replace('_', " "));
                        }
                    }
                    item["documents"] = json!(names);
                }
            }
        }
    }

    Ok(workflows)
}

pub fn string_values(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
