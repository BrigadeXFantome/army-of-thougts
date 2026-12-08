use arm_core::cim::CimNode;
use arm_core::types::NoiseLevel;

pub struct RiskScorer;

impl RiskScorer {
    pub fn calculate_detection_risk(target: &CimNode, noise_level: &NoiseLevel) -> f32 {
        let base_risk = target.risk_score;
        
        let noise_multiplier = match noise_level {
            NoiseLevel::Low => 0.5,
            NoiseLevel::Medium => 1.0,
            NoiseLevel::High => 2.0,
        };

        let raw_risk = base_risk * noise_multiplier;
        raw_risk.min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arm_core::cim::CimNode;
    use std::collections::HashMap;

    fn create_test_node(risk: f32) -> CimNode {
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
    fn test_low_noise_risk() {
        let node = create_test_node(0.6);
        let risk = RiskScorer::calculate_detection_risk(&node, &NoiseLevel::Low);
        assert!((risk - 0.3).abs() < f32::EPSILON);
    }

    #[test]
    fn test_high_noise_risk_capped() {
        let node = create_test_node(0.6);
        let risk = RiskScorer::calculate_detection_risk(&node, &NoiseLevel::High);
        assert_eq!(risk, 1.0);
    }

    #[test]
    fn test_medium_noise_risk() {
        let node = create_test_node(0.4);
        let risk = RiskScorer::calculate_detection_risk(&node, &NoiseLevel::Medium);
        assert!((risk - 0.4).abs() < f32::EPSILON);
    }
}
