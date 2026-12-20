#!/usr/bin/env bash
# Run by sync-footage.sh before anything else. Writes src/manual.json: the steps of the assembly
# manual and the names of its pictures, as they are right now. The timeline reads that file, so the
# video works before the manual exists (no pictures, our own step titles) and picks the pictures
# and the manual's wording up the next time `pnpm sync`, `pnpm dev` or `pnpm verify` runs.
set -euo pipefail
cd "$(dirname "$0")"
python3 - <<'EOF'
import json, os

manual = os.path.join("..", "docs", "manual")
steps = []
path = os.path.join(manual, "steps.json")
if os.path.isfile(path):
    with open(path, encoding="utf-8") as f:
        steps = [{k: s.get(k, [] if k == "need" else "") for k in ("id", "title", "tag", "need", "img")} for s in json.load(f)]
img = os.path.join(manual, "img")
pics = sorted(n[:-4] for n in os.listdir(img) if n.endswith(".png")) if os.path.isdir(img) else []
with open(os.path.join("src", "manual.json"), "w", encoding="utf-8") as f:
    json.dump({"steps": steps, "pics": pics}, f, indent=1, ensure_ascii=False)
    f.write("\n")
print("manual: %d steps, %d pictures" % (len(steps), len(pics)))
EOF
