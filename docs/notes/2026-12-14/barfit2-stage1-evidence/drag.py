from win import *
with Win('w200',label='value') as w:
 dim(w)
 drag(w,'value',[(481,354),(487,354),(494,354),(507,354),(525,354),(547,354),(547,354)])
 drag(w,'label',[(310,545),(314,548),(319,557),(333,569),(345,582),(354,590),(354,590)])
with Win('w200',label='locked') as w:
 start(w); w.press('Rectangle')
 for u,v in [(0,0),(60,60)]:w.click(*xyz(w,u,v))
 w.press('Pick');w.click(*xyz(w,25,0));w.press('Dimension');bar(w,'locked')
 drag(w,'locked',[(357,443),(357,435),(357,429),(369,420),(376,429),(357,433),(357,435),(354,437),(354,437)])
