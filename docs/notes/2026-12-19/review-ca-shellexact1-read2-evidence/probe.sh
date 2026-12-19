#!/bin/bash
python3 "$REVIEW/link.py" read2/runner read2/probes.rs > "$R/probes.link" 2>&1 && "$R/runner" > "$R/probes.log" 2>&1
/usr/bin/head -26 "$R/probes.link" | /usr/bin/cut -c1-160
/usr/bin/head -25 "$R/probes.log"
