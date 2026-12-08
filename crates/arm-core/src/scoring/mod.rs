use crate::cim::CimNode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctrineWeights {
    pub furtivity: f32,
    pub speed: f32,
    pub impact: f32,
}

impl Default for DoctrineWeights {
    fn default() -> Self {
        Self { furtivity: 0.9, speed: 0.1, impact: 0.5 }
    }
}

pub struct UtilityScorer {
    weights: DoctrineWeights,
}

impl UtilityScorer {
    pub fn new(weights: DoctrineWeights) -> Self {
        Self { weights }
    }

    pub fn calculate_utility_score(&self, target: &CimNode, action_noise: f32) -> f32 {
        let risk_cost = target.risk_score * self.weights.furtivity * action_noise;
        let value_reward = target.value_score * self.weights.impact;
        value_reward - risk_cost
    }

    pub fn select_best_target<'a>(&self, candidates: &[&'a CimNode], action_noise: f32) -> Option<&'a CimNode> {
        let mut best_node: Option<&CimNode> = None;
        let mut best_score = f32::MIN;

        for candidate in candidates {
            let score = self.calculate_utility_score(candidate, action_noise);
            if score > best_score {
                best_score = score;
                best_node = Some(candidate);
            }
        }
        best_node
    }
}
