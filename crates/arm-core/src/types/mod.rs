use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CampaignPhase { Recon, Access, Privesc, Lateral, Exfil }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ActionType { ReconScan, ExploitExecute, CredentialTheft, C2Beacon }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Constraints {
    pub max_noise: NoiseLevel,
    pub timeout_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NoiseLevel { Low, Medium, High }

impl From<&str> for NoiseLevel {
    fn from(s: &str) -> Self {
        match s {
            "Low" => NoiseLevel::Low,
            "Medium" => NoiseLevel::Medium,
            _ => NoiseLevel::High,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Intent {
    pub intent_id: Uuid,
    pub parent_intent_id: Option<Uuid>,
    pub timestamp: DateTime<Utc>,
    pub campaign_phase: CampaignPhase,
    pub action: Action,
    pub constraints: Constraints,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    pub type_: ActionType,
    pub tool: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub intent_id: Uuid,
    pub status: Status,
    pub exit_code: i32,
    pub data: ObservationData,
    pub twin_analysis: TwinAnalysis,
    pub latency_ms: u64,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Status { Success, Failure, Detected, Timeout }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationData {
    pub raw_output: String,
    pub structured_entities: Vec<StructuredEntity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredEntity {
    pub entity_type: String,
    pub attributes: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwinAnalysis {
    pub risk_score: f32,
    pub utility_score: f32,
    pub triggered_rules: Vec<String>,
}
