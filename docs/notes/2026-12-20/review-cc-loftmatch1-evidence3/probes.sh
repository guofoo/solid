set -e
for job in "$@"; do
 export LABEL=${job%-*}
 action=${job#*-}
 if [ "$LABEL" = main ];then cd "$MAIN";else cd "$TREE";fi
 log=$REVIEW/$job.log
 start=$(/bin/date +%s)
 printf 'BEGIN %s\n' "$job" > "$log"
 code=0
 (ulimit -t 1800; command cargo run --release --offline -p solid-model --example review_cc3_probe -- "$action") >> "$log" 2>&1 || code=$?
 printf '%s exit %s %s seconds\n' "$job" "$code" "$(( $(/bin/date +%s)-start ))" | /usr/bin/tee -a "$REVIEW/times"
 if [ "$code" != 0 ];then /usr/bin/tail -18 "$log";exit "$code";fi
done
