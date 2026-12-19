. "$FIRST/review-run.sh"
review_run touchmain python3 -uB "$REVIEW/touch.py" main
review_run touchtag python3 -uB "$REVIEW/touch.py" tag
review_run edgemain python3 -uB "$REVIEW/edges.py" main bad movedok movedbad movedplain live stray ambiguous legacyname
review_run older python3 -uB "$REVIEW/oldreader.py" main tag
bash "$REVIEW/ui.sh" parent- 1
review_run moremain python3 -uB "$REVIEW/morewin.py" 1 triple twomir original original-inner again reuse branch rename-late fail duplicate old oldgrid
review_run fallbackold python3 -uB "$REVIEW/fallback.py" main tag
