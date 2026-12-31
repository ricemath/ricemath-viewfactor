"""Run assistant metadata acceptance checks without a Python test framework."""

import copy
import importlib.resources
import json
import runpy
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[2]


class Record(NamedTuple):
    """Exercise conversion of nested records to JSON objects."""

    value: object


def main() -> None:
    """Given metadata and package, when checked, then coverage, examples and search agree."""
    vf = importlib.import_module("pyrmathviewfactor")
    checker = runpy.run_path(str(ROOT / "tools/check_assistant.py"))
    assert checker["simple"](Record([Record(1.0), None])) == {"value": [{"value": 1.0}, None]}
    data = json.loads((ROOT / checker["DATA"]).read_text(encoding="utf-8"))
    questions = [
        line.split("\t")
        for line in (ROOT / checker["QUESTIONS"]).read_text(encoding="utf-8").splitlines()
    ]
    functions = checker["public"](vf)
    assert functions
    assert data["library"] == "pyrmathviewfactor"
    assert not checker["check"](data, questions, functions)
    assert not checker["self_test"](data, questions, functions)
    for entry in data["functions"]:
        forms = [entry["function"] + suffix for suffix in checker["FORMS"]]
        assert sorted(entry["forms"]) == sorted(n for n in forms if hasattr(vf, n))
        arguments = copy.deepcopy(entry["example"]["arguments"])
        checker["run"](functions[entry["function"]], entry)
        assert arguments == entry["example"]["arguments"]
    for name in functions:
        lost = copy.deepcopy(data)
        lost["functions"] = [e for e in lost["functions"] if e["function"] != name]
        assert f"{name}: no entry" in checker["check"](lost, questions, functions)
    resource = importlib.resources.files("pyrmathviewfactor").joinpath("assistant.json")
    assert resource.read_bytes() == (ROOT / checker["DATA"]).read_bytes()
    print(
        f"assistant acceptance: good, {len(functions)} missing-entry checks, package resource equal"
    )


if __name__ == "__main__":
    main()
