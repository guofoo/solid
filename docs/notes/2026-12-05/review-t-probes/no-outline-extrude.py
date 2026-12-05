from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'saved four trims')
press('Sketch 1');press('Edit Sketch');status()
press('Finish Sketch');press('Extrude');status();snap(name+'-attempted')

