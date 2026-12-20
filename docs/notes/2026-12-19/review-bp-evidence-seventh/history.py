from private import *
for t,k in [(ctrl,'main'),(trial,'head')]:
 private('history-'+k+sys.argv[1],t,'bp_history',(r/'history.rs').read_text())
