from window import *
n=os.environ['REVIEW_NAME']
waitfor(lambda t: 'button "Sketch 1"' in t or 'Could not open' in t,'ready');press('Sketch 1');press('Edit Sketch');t=ui()
m=re.search(r'button "(Distance [^"]+)"',t);assert m,t;print(m[1]);press(m[1]);field(2,'0');status();snap(n+'-zero')
press('Point on: Point 3, Circle 1');key('Delete');status();snap(n+'-released');save(n+'.solid',n+'-saved')
