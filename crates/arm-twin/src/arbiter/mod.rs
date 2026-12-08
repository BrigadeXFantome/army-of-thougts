use arm_core::types::Intent;
use crate::scorer::RiskScorer;
use crate::rules::RuleEngine;

/// L'Agent Arbitre.
/// Il prend une décision finale en pondérant le score d'utilité (gain) 
/// et le score de risque (coût de détection).
#[derive(Default)]
pub struct Arbiter {
    rule_engine: RuleEngine,
}

impl Arbiter {
    pub fn new() -> Self {
        Self {
            rule_engine: RuleEngine::new(),
        }
    }

    /// Analyse un Intent proposé et retourne un verdict.
    /// 
    /// Le verdict est un tuple : (Approuvé: bool, Score de Risque: f32, Règles Déclenchées: Vec<String>)
    pub fn analyze_intent(&self, intent: &Intent, target: &arm_core::cim::CimNode) -> (bool, f32, Vec<String>) {
        let triggered_rules = self.rule_engine.evaluate(intent, target);
        
        // Appel statique de la fonction de scoring
        let risk_score = RiskScorer::calculate_detection_risk(target, &intent.constraints.max_noise);
        
        // Logique d'arbitrage :
        // Si des règles critiques sont déclenchées OU si le risque dépasse un seuil (0.8), on bloque.
        let has_critical_rules = triggered_rules.iter().any(|r| r.starts_with("SIGMA-002"));
        let is_too_risky = risk_score > 0.8;
        
        let approved = !(has_critical_rules || is_too_risky);
        
        (approved, risk_score, triggered_rules)
    }
}
