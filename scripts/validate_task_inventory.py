#!/usr/bin/env python3
"""Validate the mandatory Hertz standard-library inventory and release matrix."""
from __future__ import annotations
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXPECTED = {
    'builtins','types','typing','enum','dataclasses','collections','array','heapq','bisect','queue',
    'string','re','textwrap','unicodedata','math','cmath','decimal','fractions','statistics','random',
    'os','sys','pathlib','io','shutil','glob','tempfile','json','csv','tomllib','pickle','time',
    'datetime','calendar','zoneinfo','socket','ssl','http','urllib','email','threading',
    'multiprocessing','concurrent','asyncio','logging','unittest','traceback','inspect','argparse','subprocess',
}

def main() -> int:
    text = (ROOT / 'task.md').read_text(encoding='utf-8')
    modules = re.findall(r'^- \[[ x~>]\] `([^`]+)` —', text, re.MULTILINE)
    if len(modules) != 50 or len(set(modules)) != 50 or set(modules) != EXPECTED:
        print(f'Invalid stdlib inventory: count={len(modules)}, unique={len(set(modules))}', file=sys.stderr)
        print(f'Missing: {sorted(EXPECTED - set(modules))}', file=sys.stderr)
        print(f'Unexpected: {sorted(set(modules) - EXPECTED)}', file=sys.stderr)
        return 1
    try:
        json.loads((ROOT / 'docs/compatibility-matrix.json').read_text(encoding='utf-8'))
    except (OSError, json.JSONDecodeError) as error:
        print(f'Invalid compatibility matrix: {error}', file=sys.stderr)
        return 1
    print('Hertz inventory OK: 50 required unique standard-library modules; compatibility matrix valid JSON.')
    return 0

if __name__ == '__main__':
    raise SystemExit(main())
