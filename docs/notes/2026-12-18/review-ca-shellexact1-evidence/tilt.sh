#!/bin/bash
set -e
cd "$REVIEW"
python3 ./link.py basetilt tilt.rs > basetilt.link 2>&1
./basetilt save > basetilt.log 2>&1
python3 ./link.py branchtilt tilt.rs > branchtilt.link 2>&1
./branchtilt > branchtilt.log 2>&1
