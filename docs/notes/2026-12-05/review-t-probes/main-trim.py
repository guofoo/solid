from window import *
import window
window.remote=Path(os.environ['REVIEW_BIN'])/'solid-remote'
name=os.environ['REVIEW_NAME']
waitfor(lambda t:'button "Sketch 1"' in t,'opened sketch')
press('Sketch 1');press('Edit Sketch');press('Trim')
for n,(x,y) in enumerate([(530,450),(825,450)],1):
    click(x,y);print(status().split('static_text "')[1][:0]);snap(name+'-trim'+str(n))

