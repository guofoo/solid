set -eu
bash "$S/sync.sh"
bash "$S/run.sh" fallback head9 main9
for x in both sweep;do
 bash "$S/run.sh" "$x" head9
 cp "$S/head9-$x.log" "$S/after-$x.log"
 cp "$S/base-$x.log" "$S/head9-$x.log"
done
