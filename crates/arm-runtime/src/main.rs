use crate::engine::ExecutionEngine;
use arm_core::types::Intent;
use std::io::Read;

mod engine;

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("Failed to read stdin");
    
    let engine = ExecutionEngine::new();
    
    let intent: Intent = match serde_json::from_str(&input) {
        Ok(i) => i,
        Err(e) => {
            let error_obs = arm_core::types::Observation {
                intent_id: uuid::Uuid::new_v4(),
                status: arm_core::types::Status::Failure,
                exit_code: 1,
                data: arm_core::types::ObservationData { raw_output: String::new(), structured_entities: vec![] },
                twin_analysis: arm_core::types::TwinAnalysis { 
                    risk_score: 0.0, 
                    utility_score: 0.0,
                    triggered_rules: vec![] 
                },
                latency_ms: 0,
                error_message: Some(format!("Invalid JSON: {}", e)),
            };
            println!("{}", serde_json::to_string(&error_obs).unwrap());
            return;
        }
    };

    let observation = engine.process_intent(intent);
    println!("{}", serde_json::to_string_pretty(&observation).unwrap());
}
