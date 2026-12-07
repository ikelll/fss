#!/usr/bin/env bash
set -Eeuo pipefail
: "${FSS_BIN:=target/release/fss}"
: "${FSS_DATASET:=/tmp/fss-benchmark-tree}"
: "${FSS_FILES:=10000}"
mkdir -p "$FSS_DATASET"
python3 - "$FSS_DATASET" "$FSS_FILES" <<'PY'
import os,sys
root,count=sys.argv[1],int(sys.argv[2])
for i in range(count):
    d=os.path.join(root,str(i//1000)); os.makedirs(d,exist_ok=True)
    with open(os.path.join(d,str(i)),"wb") as f: f.write(b"x"*128)
PY
printf 'tool,threads,files,real,user,sys,rss\n'
for threads in 1 2 4 8 16 32; do
  /usr/bin/time -p -o /tmp/fss-time "$FSS_BIN" --threads "$threads" --depth 0 "$FSS_DATASET" >/dev/null
  awk -v t="$threads" -v n="$FSS_FILES" '/^real/{r=$2}/^user/{u=$2}/^sys/{s=$2} END{print "fss," t "," n "," r "," u "," s ",unknown"}' /tmp/fss-time
 done
