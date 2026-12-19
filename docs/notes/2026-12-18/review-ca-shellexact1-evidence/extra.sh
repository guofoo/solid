#!/bin/bash
set -e
cd "$REVIEW"
python3 ./link.py baseextra extra.rs > baseextra.link 2>&1
./baseextra save > baseextra.log 2>&1
python3 ./link.py branchextra extra.rs > branchextra.link 2>&1
./branchextra > branchextra.log 2>&1
