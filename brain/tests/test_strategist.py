"""
Test E2E du Stratège.
"""
import sys
sys.path.insert(0, 'src')

from arm_brain.agents.strategist import run_strategist
import json

def main():
    goal = "Compromettre le serveur web 10.0.0.5"
    print(f"Lancement du Stratège avec l'objectif: {goal}")
    print("-" * 50)
    result = run_strategist(goal)
    print("Résultat final:")
    print(json.dumps(result, indent=2, default=str))

if __name__ == "__main__":
    main()
