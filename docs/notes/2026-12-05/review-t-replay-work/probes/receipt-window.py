from window import *
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'sketch')
press('Sketch 1');press('Edit Sketch');press('Trim')
click(530,450);status();snap(name+'-first')
print(rc('grab','scale=1','out='+str(out/(name+'-first.png'))))
click(825,450);status();snap(name+'-second')
print(rc('grab','scale=1','out='+str(out/(name+'-second.png'))))

