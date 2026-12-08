use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CimNode {
    pub id: String,
    pub node_type: String,
    pub ip: Option<String>,
    pub hostname: Option<String>,
    pub os: Option<String>,
    pub risk_score: f32,
    pub value_score: f32,
    pub attributes: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CimEdge {
    pub source_id: String,
    pub target_id: String,
    pub relation_type: String,
    pub weight: f32,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CyberInfraModel {
    pub nodes: HashMap<String, CimNode>,
    pub edges: HashMap<String, Vec<CimEdge>>,
}

impl Default for CyberInfraModel {
    fn default() -> Self {
        Self::new()
    }
}

impl CyberInfraModel {
    pub fn new() -> Self {
        Self { nodes: HashMap::new(), edges: HashMap::new() }
    }

    pub fn add_node(&mut self, node: CimNode) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn get_node(&self, node_id: &str) -> Option<&CimNode> {
        self.nodes.get(node_id)
    }
}
