#!/bin/sh
# Run one fault's hole_copies binary (or app binary) from the copy, logging what fails.
R=/private/tmp/claude-501/s/283008210176/scratchpad/reviewR
name=$1; shift
cd $R/mutant/src/crates/model || exit 2
/usr/bin/time -p $R/mutant/bin2/$name "$@" > $R/logs/replay/mut-$name.log 2>&1
echo "exit $?" >> $R/logs/replay/mut-$name.log
