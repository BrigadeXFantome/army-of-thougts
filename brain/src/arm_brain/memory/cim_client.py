"""
Client CIM (Cyber Infrastructure Model).
"""
from typing import List, Dict, Any, Optional

class CimClient:
    def __init__(self):
        self._cim_data = {
            "host-10.0.0.5": {
                "id": "host-10.0.0.5",
                "node_type": "HOST",
                "ip": "10.0.0.5",
                "hostname": "web-server-01",
                "os": "Windows Server 2019",
                "risk_score": 0.6,
                "value_score": 0.9
            },
            "host-10.0.0.10": {
                "id": "host-10.0.0.10",
                "node_type": "HOST",
                "ip": "10.0.0.10",
                "hostname": "ws-fin-01",
                "os": "Windows 10",
                "risk_score": 0.3,
                "value_score": 0.5
            }
        }

    def get_node(self, node_id: str) -> Optional[Dict[str, Any]]:
        return self._cim_data.get(node_id)

    def get_neighbors(self, node_id: str) -> List[Dict[str, Any]]:
        return [node for peer_id, node in self._cim_data.items() if peer_id != node_id]

    def get_all_nodes(self) -> List[Dict[str, Any]]:
        return list(self._cim_data.values())
