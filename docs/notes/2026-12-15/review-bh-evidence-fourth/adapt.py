from pathlib import Path
import os
s=Path(os.environ['S'])
t=Path(os.environ['T'])
p=s/'ui.py'
a=(t/'ui.py').read_text().split('    def change(')[0]
a=a.replace("    def ui(self):return self.rc('ui')",'''    def nodes(self,node=None):
        ans=self.rc('ui','json=1',*(['node='+node] if node else []))
        j=json.loads(ans)
        nodes=[n for tree in j.get('trees',[]) for n in tree['nodes']]
        if not nodes and node:print('NODE EMPTY',ans[:280])
        return nodes
    def ui(self):
        self.full=self.nodes()
        return '\\n'.join('#{} {} {} {} {},{} {}x{}'.format(n['id'],n['role'],('='+json.dumps(n['value'],ensure_ascii=False)) if n['role']=='text_field' else json.dumps(n['name'] or n['text'],ensure_ascii=False),n['states'],*map(round,n['bounds'])).replace('"  ','" ') for n in self.full)
    def readfield(self,node):
        n=next(n for n in self.nodes(node) if n['id']==node)
        assert n['role']=='text_field'
        with (self.run/'fields.jsonl').open('a') as out:out.write(json.dumps(n)+'\\n')
        return n['value']
    def write(self,old,new,at=None):
        target=next((n for n in self.nodes() if n['role']=='text_field' and n['value']==old and (at is None or at in n['path'])),None)
        assert target,(old,at)
        key=target['id']
        original=self.readfield(key)
        assert original==old
        self.rc('ui','type','node='+key,'t='+new,'from=0','to='+str(len(original)))
        check=self.readfield(key)
        assert check==new,(key,new,check)
        return key
    def change(self,old,new,at=None):
        self.write(old,new,at)
        self.key('ReturnKey')''')
p.write_text(a)
a=(t/'bh.py').read_text().split("if __name__")[0].replace("    (w.run/(label+'.txt'))","    (w.run/(label+'.json')).write_text(json.dumps(w.full,ensure_ascii=False))\n    (w.run/(label+'.txt'))").replace("else b))","else b))")
(s/'bh.py').write_text(a)
(s/'fieldside.py').write_text('from replay import *\ndef write(w,old,new):return w.write(old,new)\ndef driver(w,old="12",new="14"):\n    act(w,"Length 1 = "+old+" mm")\n    return w.write(old,new)\n')
a=(t/'tap-effect.py').read_text()
(s/'tap-effect.py').write_text(a)
a=(t/'label-after.py').read_text().replace("w.rc('key','t=18','wait=1')","w.write(re.search(r'text_field =\"(12|14)\" focusable,focused',u)[1],'18')").replace("        say('LABEL'", """        pick(w,'Extrude 3')
        body=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'final Extrude 3')
        snap(w,'body',True,body)
        say('VOLUME',name,re.findall('volume [0-9.]+ mm3',body))
        say('LABEL'""")
(s/'label-after.py').write_text(a)
