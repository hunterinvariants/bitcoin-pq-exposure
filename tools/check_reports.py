#!/usr/bin/env python3
"""Validate exposure reports and batches against their JSON Schemas.

    python3 tools/check_reports.py samples/*.json spec/test-vectors/batch-v0.3.json

A report is checked against spec/report.schema.json, a batch (section 13)
against spec/batch.schema.json. The batch vector file is read as the batches
its cases expect. Needs the jsonschema package (pip install jsonschema). The
schemas check names, types and codes; tools/check_plan.py,
tools/check_batch.py and the Rust tests check how the fields relate.
"""
import json
import os
import sys

try:
    import jsonschema
except ImportError:
    sys.exit("this tool needs the jsonschema package: pip install jsonschema")

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def documents(path, current):
    """(name, schema, document) for each document in a file.

    A case of the batch vector file expects a batch with the spec version
    the file was made for. Section 13 has not changed since, so the vectors
    still apply: as in tests/build.rs, a batch with the file's version is
    checked as one of the current version.
    """
    doc = json.load(open(path))
    if "cases" in doc and "destinations" in doc:
        out = []
        for case in doc["cases"]:
            batch = dict(case["expected"])
            if batch.get("spec_version") == doc["spec_version"]:
                batch["spec_version"] = current
            out.append((f"{path} {case['id']}", "batch", batch))
        return out
    return [(path, "batch" if "transactions" in doc else "report", doc)]


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__.strip().splitlines()[2].strip())
    validators = {}
    for name in ("report", "batch"):
        schema = json.load(open(os.path.join(ROOT, "spec", f"{name}.schema.json")))
        jsonschema.Draft202012Validator.check_schema(schema)
        validators[name] = jsonschema.Draft202012Validator(schema, format_checker=jsonschema.FormatChecker())
    current = validators["batch"].schema["properties"]["spec_version"]["const"]
    failed = 0
    for path in sys.argv[1:]:
        for name, kind, doc in documents(path, current):
            errors = sorted(validators[kind].iter_errors(doc), key=lambda e: list(e.absolute_path))
            if errors:
                failed += 1
                print(f"FAIL  {name}")
                for e in errors[:10]:
                    where = "/".join(str(p) for p in e.absolute_path) or "(root)"
                    print(f"      {where}: {e.message[:200]}")
            else:
                print(f"ok    {name}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
