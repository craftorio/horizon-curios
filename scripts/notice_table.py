"""Print the rows of the table in NOTICE.md from scripts/copied.json. Usage: python3 -I scripts/notice_table.py"""
import json
import os

here = os.path.dirname(os.path.abspath(__file__))
for src, dst, change in json.load(open(os.path.join(here, "copied.json"))):
    print(f"| `{src}` | `{dst}` | {change} |")
