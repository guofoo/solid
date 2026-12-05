#!/bin/sh
# Run one fault's app test binary from the copy's app folder.
R=/private/tmp/claude-501/s/283008210176/scratchpad/reviewR
name=$1; shift
cd $R/mutant/src/app || exit 2
TMPDIR=$R/logs/replay /usr/bin/time -p $R/mutant/bin2/$name "$@" > $R/logs/replay/mut-$name.log 2>&1
echo "exit $?" >> $R/logs/replay/mut-$name.log
