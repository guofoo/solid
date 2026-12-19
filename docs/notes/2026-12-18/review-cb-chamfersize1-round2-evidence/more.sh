run_logged() {
 label="$1"; shift
 start=$(/bin/date +%s)
 "$@" > "$P/$label.log" 2>&1
 result=$?
 echo "$label $start $result $(($(/bin/date +%s)-start))" | /usr/bin/tee -a "$P/timing"
 /usr/bin/tail -4 "$P/$label.log"
}
