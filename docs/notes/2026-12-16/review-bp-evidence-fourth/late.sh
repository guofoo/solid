. "$FIRST/review-run.sh"
review_run kinds python3 -uB "$REVIEW/kinds.py" mixedshort mixedlong wrongdup shortbad threebad dupe point sketch_points mirror circular uncounted linear_row
review_run fresh python3 -uB "$REVIEW/fresh.py"
