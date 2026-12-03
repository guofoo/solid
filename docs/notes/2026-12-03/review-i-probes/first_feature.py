from window_common import *
p=o/'first-extrude.solid'
js=json.loads(Path('docs/notes/2026-12-03/by-hand-7/bracket.solid').read_text())
sk=js['items'][0]['sketch'];sk.update(points=[{'id':1,'at':[2,3]}],curves=[],outlines=[],constraints=[],next_ids=[2,1,1]);p.write_text(json.dumps(js))
with opened(p,'first-extrude') as w:
    w.rc('key','c=KeyB','ctrl=1','wait=1')
    trace=[]
    def check():
        text=w.rc('ui','find','role=static_text')
        rows=[x for x in re.findall(r'button "([^"]+)"',w.rc('ui','find','role=button')) if re.search(r'\((failed|checking|waiting|left out)\)',x)]
        msg=next((x for x in text.splitlines() if re.search(r' 11,\d+',x)),'')
        state=(msg,rows)
        if not trace or trace[-1]!=state:trace.append(state);print(state,flush=True)
        if 'Extrude 1 (failed)' in rows and not any('checking' in r for r in rows) and ('feature' in msg.lower() or 'wait' in msg.lower()) and 'rebuilding' not in msg.lower():return True
        if 'Could not open' in text or 'Cannot open' in text:raise AssertionError(text)
        return False
    w.until('first solid feature Extrude 1 is failed, round has had its final answer',check)
    w.frame('first-extrude-failed')
