# python/common/src/common/inputs.py
import re
from pathlib import Path

REPO_ROOT = next(p for p in Path(__file__).resolve().parents if (p / ".git").exists())


def read_input(script: str, example: bool = False) -> str:
    path = Path(script).resolve()
    year = re.search(r"20\d\d", path.parent.name).group()
    day = re.search(r"day\d\d", path.stem).group()
    folder = "test_input" if example else "input"
    return (REPO_ROOT / "inputs/aoc" / year / folder / f"{day}.txt").read_text()