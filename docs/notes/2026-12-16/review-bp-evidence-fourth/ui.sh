. "$FIRST/review-run.sh"
review_run stray python3 -uB "$REVIEW/straywin.py" head main
for tree in head main tag; do review_run "touch-$tree" python3 -uB "$REVIEW/touch.py" "$tree"; done
review_run sample python3 -uB "$REVIEW/extra.py" legacy rename
review_run names python3 -uB "$REVIEW/confirm.py" 0
review_run nested python3 -uB "$REVIEW/side.py" double rev count rows
review_run solidpick python3 -uB "$REVIEW/solidpick.py" 0
review_run older python3 -uB "$REVIEW/oldreader.py" main tag
review_run finish python3 -uB "$REVIEW/replay.py" linear mirror linear-fillet mirror-fillet
