#!/usr/bin/env python3
"""Bounded source loading receipt; the visible text still must be inspected."""
import datetime,hashlib,json,pathlib,sys
path=pathlib.Path(sys.argv[1]);lines=path.read_text().splitlines();start=int(sys.argv[2]) if len(sys.argv)>2 else 1;end=min(int(sys.argv[3]),len(lines)) if len(sys.argv)>3 else len(lines)
print(f'FILE {path} LINES {start}-{end} OF {len(lines)}')
print('\n'.join(lines[start-1:end]))
record={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'path':str(path),'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'start':start,'end':end,'file_lines':len(lines),'kind':'visible bounded text; not a semantic acceptance attestation'}
with (pathlib.Path(__file__).parent/'read-receipts.jsonl').open('a') as out:out.write(json.dumps(record)+'\n')
