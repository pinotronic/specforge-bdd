use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::{
    actor::Actor, business_rule::BusinessRule, example::Example, feature::Feature,
    project::Project, scenario::Scenario,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectExportData {
    pub project: Project,
    pub actors: Vec<Actor>,
    pub features: Vec<FeatureExportData>,
    pub exported_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FeatureExportData {
    pub feature: Feature,
    pub rules: Vec<RuleExportData>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RuleExportData {
    pub rule: BusinessRule,
    pub examples: Vec<Example>,
    pub scenarios: Vec<Scenario>,
}
