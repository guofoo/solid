#!/bin/sh
# usage: props.sh <remote-client> <pid> [row]; presses the Objects row (if given) and prints Properties' text and the status
R="$1"; P="$2"; ROW="$3"
if [ -n "$ROW" ]; then
  ID=$("$R" "$P" ui | /usr/bin/grep "button \"$ROW\"" | /usr/bin/head -1 | /usr/bin/sed -E 's/^ *#([0-9a-f]+) .*/\1/')
  "$R" "$P" ui act node="$ID" press wait=1 > /dev/null 2>&1
fi
"$R" "$P" ui wait q=checking gone=1 timeout_ms=120000 > /dev/null 2>&1
"$R" "$P" ui json=1 | /usr/bin/python3 -I -c '
import json,sys
t=json.load(sys.stdin)
for tr in t["trees"]:
    for n in tr["nodes"]:
        b=n.get("bounds") or [0,0,0,0]
        if b[0]>=1075 and b[1]<400 and n["role"] in ("static_text","text_field"):
            print("   ", n["role"], "|", n.get("text") or n.get("value") or n.get("name"))
        if n["role"]=="static_text" and b[1]>780 and b[0]<20:
            print("   status |", n.get("text") or n.get("name"))
'
