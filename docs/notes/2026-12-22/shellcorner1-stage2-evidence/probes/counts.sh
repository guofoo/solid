#!/bin/sh
# counts.sh <main.tsv> <head.tsv>: the three counts of item 3 and the gains
awk -F'\t' '
NR==FNR { if (FNR>1) { me[$1]=$2; mc[$1]=$4; mv[$1]=$3 } ; next }
FNR>1 {
  k=$1; he=$2; hc=$4; hv=$3; s=substr(k,1,1); f=substr(k,2,1)
  n++
  if (me[k]=="exact" && he!="exact") { lost++; print "LOST", k }
  if (me[k]=="exact" && mc[k]=="R" && he=="exact" && hc=="S") rs++
  if (me[k]!="exact" && he=="exact") { gained++; print "GAINED", k, hc, hv, "(main " mc[k] ")" }
  if (he=="exact" && hc=="R") { rolled++; print "ROLLED", k, hv, (hv==mv[k] ? "same as main to 9 decimals" : "differs from main " mv[k]) }
  if (he=="exact" && hc=="-") { print "NEITHER", k, hv }
  if (he!="exact") { notx++; print "NOTEXACT", k, hc, "(main " me[k] " " mc[k] ")" }
}
END { printf "rows %d; exact on main and not on head %d; rolled on main and sharp on head, exact on both %d; still rolled on head %d; not exact on main and exact on head %d; not exact on head %d\n", n, lost, rs, rolled, gained, notx }
' "$1" "$2"
