use arm_core::cim::{CyberInfraModel, CimNode};
use arm_core::scoring::{DoctrineWeights, UtilityScorer};
use arm_core::types::{Intent, Observation, ObservationData, Status, StructuredEntity, TwinAnalysis};
use arm_twin::Arbiter;
use std::collections::HashMap;

/// Le moteur d'exécution qui orchestre la logique métier.
pub struct ExecutionEngine {
    arbiter: Arbiter,
    scorer: UtilityScorer,
    cim: CyberInfraModel,
}

impl ExecutionEngine {
    pub fn new() -> Self {
        // Initialisation du CIM de test
        let mut cim = CyberInfraModel::new();
        let target_web = CimNode {
            id: "host-10.0.0.5".to_string(),
            node_type: "HOST".to_string(),
            ip: Some("10.0.0.5".to_string()),
            hostname: Some("web-server-01".to_string()),
            os: Some("Windows Server 2019".to_string()),
            risk_score: 0.6,
            value_score: 0.9,
            attributes: HashMap::new(),
        };
        cim.add_node(target_web);

        Self {
            arbiter: Arbiter::new(),
            scorer: UtilityScorer::new(DoctrineWeights::default()),
            cim,
        }
    }

    /// Traite un Intent et retourne une Observation.
    pub fn process_intent(&self, intent: Intent) -> Observation {
        // 1. Récupération de la cible
        let target_node = match self.cim.get_node("host-10.0.0.5") {
            Some(node) => node,
            None => return self.create_error_observation(intent.intent_id, "Target not found in CIM"),
        };

        // 2. Calcul du Score d'Utilité (Gain - Coût)
        // Le bruit est estimé à 0.5 pour la simulation
        let utility_score = self.scorer.calculate_utility_score(target_node, 0.5);

        // 3. Analyse par l'Arbitre (Defender Twin)
        let (approved, risk_score, triggered_rules) = self.arbiter.analyze_intent(&intent, target_node);

        // 4. Si l'action est stratégiquement mauvaise (score négatif) ou bloquée par l'Arbitre
        if !approved || utility_score < 0.0 {
            return Observation {
                intent_id: intent.intent_id,
                status: Status::Detected,
                exit_code: 2,
                data: ObservationData { 
                    raw_output: "Intent blocked by Strategic Arbiter or OpSec Twin".to_string(), 
                    structured_entities: vec![] 
                },
                twin_analysis: TwinAnalysis { 
                    risk_score, 
                    utility_score,
                    triggered_rules 
                },
                latency_ms: 5,
                error_message: Some(format!("OpSec/Strategy violation. Utility: {:.2}, Risk: {:.2}", utility_score, risk_score)),
            };
        }

        // 5. Simulation d'exécution (Reflex Agent)
        Observation {
            intent_id: intent.intent_id,
            status: Status::Success,
            exit_code: 0,
            data: ObservationData {
                raw_output: r#"{"host": "10.0.0.5", "open_ports": [80, 443, 3389]}"#.to_string(),
                structured_entities: vec![
                    StructuredEntity {
                        entity_type: "HOST".to_string(),
                        attributes: serde_json::json!({
                            "ip": "10.0.0.5",
                            "hostname": "web-server-01",
                            "os": "Windows Server 2019",
                            "open_ports": [80, 443, 3389]
                        }),
                    }
                ],
            },
            twin_analysis: TwinAnalysis { 
                risk_score, 
                utility_score,
                triggered_rules 
            },
            latency_ms: 150,
            error_message: None,
        }
    }

    fn create_error_observation(&self, intent_id: uuid::Uuid, msg: &str) -> Observation {
        Observation {
            intent_id,
            status: Status::Failure,
            exit_code: 1,
            data: ObservationData { raw_output: String::new(), structured_entities: vec![] },
            twin_analysis: TwinAnalysis { risk_score: 0.0, utility_score: 0.0, triggered_rules: vec![] },
            latency_ms: 0,
            error_message: Some(msg.to_string()),
        }
    }
}
