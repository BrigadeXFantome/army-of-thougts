use arm_core::types::{ActionType, Intent, NoiseLevel};
use arm_core::cim::CimNode;

#[derive(Debug, Clone)]
pub struct DetectionRule {
    pub rule_id: String,
    pub description: String,
    pub severity: f32,
}

impl DetectionRule {
    pub fn new(id: &str, desc: &str, severity: f32) -> Self {
        Self { 
            rule_id: id.to_string(), 
            description: desc.to_string(), 
            severity 
        }
    }

    pub fn is_triggered(&self, intent: &Intent, target: &CimNode) -> bool {
        let is_high_noise = matches!(intent.constraints.max_noise, NoiseLevel::High);
        let is_risky_target = target.risk_score > 0.5;
        let is_aggressive_recon = matches!(intent.action.type_, ActionType::ReconScan) && is_high_noise;
        is_aggressive_recon && is_risky_target
    }
}

#[derive(Default)]
pub struct RuleEngine {
    rules: Vec<DetectionRule>,
}

impl RuleEngine {
    pub fn new() -> Self {
        let mut engine = Self { rules: Vec::new() };
        engine.rules.push(DetectionRule::new("SIGMA-001", "Aggressive scan on high-risk host", 0.8));
        engine.rules.push(DetectionRule::new("SIGMA-002", "Exploit execution on critical asset", 0.95));
        engine
    }

    pub fn evaluate(&self, intent: &Intent, target: &CimNode) -> Vec<String> {
        self.rules
            .iter()
            .filter(|rule| rule.is_triggered(intent, target))
            .map(|rule| rule.rule_id.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arm_core::types::{Action, CampaignPhase, Constraints, Intent};
    use std::collections::HashMap;
    use uuid::Uuid;
    use chrono::Utc;

    fn create_test_intent(noise: NoiseLevel, action_type: ActionType) -> Intent {
        Intent {
            intent_id: Uuid::new_v4(),
            parent_intent_id: None,
            timestamp: Utc::now(),
            campaign_phase: CampaignPhase::Recon,
            action: Action {
                type_: action_type,
                tool: "nmap".to_string(),
                parameters: serde_json::json!({}),
            },
            constraints: Constraints { 
                max_noise: noise, 
                timeout_ms: 5000 
            },
            rationale: "Test".to_string(),
        }
    }

    fn create_test_target(risk: f32) -> CimNode {
        CimNode {
            id: "test-node".to_string(),
            node_type: "HOST".to_string(),
            ip: Some("1.1.1.1".to_string()),
            hostname: Some("test".to_string()),
            os: Some("Linux".to_string()),
            risk_score: risk,
            value_score: 0.5,
            attributes: HashMap::new(),
        }
    }

    #[test]
    fn test_sigma_001_triggered() {
        let engine = RuleEngine::new();
        let intent = create_test_intent(NoiseLevel::High, ActionType::ReconScan);
        let target = create_test_target(0.6);
        let rules = engine.evaluate(&intent, &target);
        assert!(rules.contains(&"SIGMA-001".to_string()));
    }

    #[test]
    fn test_sigma_001_not_triggered_low_noise() {
        let engine = RuleEngine::new();
        let intent = create_test_intent(NoiseLevel::Low, ActionType::ReconScan);
        let target = create_test_target(0.6);
        let rules = engine.evaluate(&intent, &target);
        assert!(!rules.contains(&"SIGMA-001".to_string()));
    }
}
