#!/usr/bin/env python3
"""Validate exposure reports against spec/report.schema.json.

    python3 tools/check_reports.py samples/*.json

Needs the jsonschema package (pip install jsonschema). The schema checks
names, types and codes; tools/check_plan.py and the Rust tests check how the
fields relate.
"""
import json
import os
import sys

try:
    import jsonschema
except ImportError:
    sys.exit("this tool needs the jsonschema package: pip install jsonschema")

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__.strip().splitlines()[2].strip())
    schema = json.load(open(os.path.join(ROOT, "spec", "report.schema.json")))
    jsonschema.Draft202012Validator.check_schema(schema)
    validator = jsonschema.Draft202012Validator(schema, format_checker=jsonschema.FormatChecker())
    failed = 0
    for path in sys.argv[1:]:
        report = json.load(open(path))
        errors = sorted(validator.iter_errors(report), key=lambda e: list(e.absolute_path))
        if errors:
            failed += 1
            print(f"FAIL  {path}")
            for e in errors[:10]:
                where = "/".join(str(p) for p in e.absolute_path) or "(root)"
                print(f"      {where}: {e.message[:200]}")
        else:
            print(f"ok    {path}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
