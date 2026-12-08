"""
Agent Stratège.
"""
from langgraph.graph import StateGraph, END
from typing import TypedDict, List, Dict, Any
import uuid
from datetime import datetime, timezone

from arm_brain.tools.runtime_bridge import RuntimeBridge

class StrategistState(TypedDict):
    goal: str
    current_phase: str
    current_intent: Dict[str, Any]
    observation: Dict[str, Any]
    history: List[Dict[str, Any]]
    step_count: int
    status: str

def create_strategist_graph():
    def plan_node(state: StrategistState) -> Dict[str, Any]:
        goal = state["goal"]
        obs = state.get("observation", {})
        
        if not obs or obs.get("status") == "Failure":
            intent = {
                "intent_id": str(uuid.uuid4()),
                "parent_intent_id": None,
                "timestamp": datetime.now(timezone.utc).isoformat(),
                "campaign_phase": "Recon",
                "action": {
                    "type_": "ReconScan",
                    "tool": "nmap",
                    "parameters": {"target": "10.0.0.5"}
                },
                "constraints": {"max_noise": "Low", "timeout_ms": 5000},
                "rationale": f"Initial stealth scan for goal: {goal}"
            }
            phase_update = "Recon"
        elif obs.get("status") == "Success":
            intent = {
                "intent_id": str(uuid.uuid4()),
                "parent_intent_id": obs.get("intent_id"),
                "timestamp": datetime.now(timezone.utc).isoformat(),
                "campaign_phase": "Access",
                "action": {
                    "type_": "ExploitExecute",
                    "tool": "metasploit",
                    "parameters": {"target": "10.0.0.5", "exploit": "ms17_010"}
                },
                "constraints": {"max_noise": "Medium", "timeout_ms": 10000},
                "rationale": "Exploit execution after successful recon."
            }
            phase_update = "Access"
        else:
            intent = {
                "intent_id": str(uuid.uuid4()),
                "parent_intent_id": obs.get("intent_id"),
                "timestamp": datetime.now(timezone.utc).isoformat(),
                "campaign_phase": "Recon",
                "action": {
                    "type_": "ReconScan",
                    "tool": "nmap",
                    "parameters": {"target": "10.0.0.10"}
                },
                "constraints": {"max_noise": "Low", "timeout_ms": 5000},
                "rationale": "Fallback to secondary target after detection."
            }
            phase_update = "Recon"

        return {"current_intent": intent, "current_phase": phase_update}

    def execute_node(state: StrategistState) -> Dict[str, Any]:
        bridge = RuntimeBridge()
        intent = state["current_intent"]
        observation = bridge.execute_intent(intent)
        new_history = state.get("history", []) + [observation]
        return {"observation": observation, "history": new_history, "step_count": state.get("step_count", 0) + 1}

    def evaluate_node(state: StrategistState) -> Dict[str, Any]:
        obs = state["observation"]
        status = obs.get("status")
        if status == "Success":
            return {"status": "ongoing"}
        elif status == "Detected":
            return {"status": "adapt"}
        else:
            return {"status": "retry"}

    def should_continue(state: StrategistState) -> str:
        obs = state.get("observation", {})
        status = obs.get("status")
        step_count = state.get("step_count", 0)
        current_phase = state.get("current_phase", "Recon")
        
        if status == "Success" and current_phase == "Access":
            return "end"
        if step_count > 5:
            return "end"
        return "continue"

    graph = StateGraph(StrategistState)
    graph.add_node("plan", plan_node)
    graph.add_node("execute", execute_node)
    graph.add_node("evaluate", evaluate_node)
    graph.set_entry_point("plan")
    graph.add_edge("plan", "execute")
    graph.add_edge("execute", "evaluate")
    graph.add_conditional_edges("evaluate", should_continue, {"continue": "plan", "end": END})
    return graph.compile()

def run_strategist(goal: str) -> Dict[str, Any]:
    graph = create_strategist_graph()
    initial_state = {
        "goal": goal,
        "current_phase": "Recon",
        "current_intent": {},
        "observation": {},
        "history": [],
        "step_count": 0,
        "status": "init"
    }
    return graph.invoke(initial_state)
