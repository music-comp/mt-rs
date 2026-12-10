import json
import re
import sys
from pathlib import Path

home = Path(__file__).parent
source = Path('/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x')
paths = (home / 'query-inputs.txt').read_text().splitlines()
# Same literal expression as the rg ERE, spelled with Python's explicit ASCII whitespace.
pattern = re.compile(r'figured_bass|Realization|Figure[ \t\r\v\f]*\{|realize\(')
rows = []
errors = []
for rel in paths:
    try:
        lines = (source / rel).read_bytes().decode('utf-8').splitlines()
    except Exception as exc:
        errors.append({'path': rel, 'error': repr(exc)})
        continue
    for number, line in enumerate(lines, 1):
        if pattern.search(line):
            rows.append({'path': rel, 'line': number, 'text': line})
(home / 'query-python-rows.json').write_text(json.dumps(rows, ensure_ascii=False, indent=2) + '\n')
(home / 'query-python-errors.json').write_text(json.dumps(errors, indent=2) + '\n')
for row in rows:
    print(f"{row['path']}:{row['line']}:{row['text']}")
print(f'python_rows={len(rows)} read_errors={len(errors)}', file=sys.stderr)
if errors:
    raise SystemExit(2)
