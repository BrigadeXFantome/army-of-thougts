"""
Module de communication entre le Brain Python et le Runtime Rust.
"""
import json
import subprocess
from pathlib import Path
from typing import Any, Dict, Optional


class RuntimeBridge:
    def __init__(self, binary_path: Optional[str] = None):
        if binary_path is not None:
            self.binary_path = Path(binary_path)
        else:
            file_path = Path(__file__).resolve()
            # .../army-of-thougts/brain/src/arm_brain/tools/runtime_bridge.py -> parents[5] est la racine du repo
            workspace_from_file = file_path.parents[5] if len(file_path.parents) > 5 else file_path.parent

            potential_paths = [
                workspace_from_file / "target" / "debug" / "arm-runtime",
                Path.cwd() / "target" / "debug" / "arm-runtime",
                Path.cwd().parent / "target" / "debug" / "arm-runtime",
            ]

            self.binary_path = None
            for candidate in potential_paths:
                if candidate.exists():
                    self.binary_path = candidate
                    break

            if self.binary_path is None:
                raise FileNotFoundError(
                    "Runtime binary not found. Please ensure 'cargo build' has been run at workspace root. "
                    f"Searched in: {[str(p) for p in potential_paths]}"
                )

        if not self.binary_path.exists():
            raise FileNotFoundError(f"Runtime binary not found at {self.binary_path}")

    def execute_intent(self, intent_dict: Dict[str, Any]) -> Dict[str, Any]:
        intent_json = json.dumps(intent_dict)
        try:
            result = subprocess.run(
                [str(self.binary_path)],
                input=intent_json,
                capture_output=True,
                text=True,
                check=True,
                timeout=30,
            )
            return json.loads(result.stdout)
        except subprocess.CalledProcessError as e:
            return {
                "intent_id": intent_dict.get("intent_id", "unknown"),
                "status": "Failure",
                "exit_code": e.returncode,
                "data": {"raw_output": e.stderr, "structured_entities": []},
                "twin_analysis": {"risk_score": 0.0, "utility_score": 0.0, "triggered_rules": []},
                "latency_ms": 0,
                "error_message": f"Runtime execution failed: {e.stderr}",
            }
        except Exception as e:
            return {
                "intent_id": intent_dict.get("intent_id", "unknown"),
                "status": "Timeout",
                "exit_code": -1,
                "data": {"raw_output": str(e), "structured_entities": []},
                "twin_analysis": {"risk_score": 0.0, "utility_score": 0.0, "triggered_rules": []},
                "latency_ms": 0,
                "error_message": f"Bridge error: {str(e)}",
            }
