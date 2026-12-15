from fieldside import *
def probe(mode):
    name='prompt-'+mode
    guarded=mode.startswith('save')
    with window(name,source=base('marked',0),binary=r/'diagnostic' if guarded else None) as w:
        edit(w);opened(w)
        act(w,'Length 1 = 12 mm');w.change('12','16')
        act(w,'Undo');opened(w);act(w,'Redo')
        driver(w,'16')
        t=snap(w,'typed')
        assert state(t)=='checking' and 'Length 1 = 16 mm' in t and '"14" focusable,focused' in t
        assert json.loads(w.path.read_text())['items'][5]['sketch']['constraints'][-2]['value']==12.0
        if mode.endswith('control'):snap(w,'checked',False,opened(w))
        if 'return' in mode:w.key('ReturnKey');snap(w,'return')
        # The live trial always has unsaved 16 (or after commit 14), versus 12 on disk.
        # Only exercise the prompt's Cancel on the live trial.
        say('request',w.rc('close'))
        t=snap(w,'prompt',True)
        assert 'Save changes before closing?' in t
        if 'waitprompt' in mode:snap(w,'afterprompt',True,opened(w))
        if guarded:
            assert ui.b==r/'diagnostic'
            node=re.findall(r'#([0-9a-f]+) button "Save" focusable',t)[-1]
            say(w.rc('ui','act','node='+node,'press','wait=1'))
        else:act(w,'Cancel')
        snap(w,'choice',True)
        t=snap(w,'answer',True,ready(w))
        wait(w.ui,lambda t:'Saving ...' not in t,'prompt save complete')
        say('CHECK',mode,'typed',re.findall('text_field ="([^"]*)"',t),'on disk',json.loads(w.path.read_text())['items'][5]['sketch']['constraints'][-2]['value'])
        if not mode.endswith('control'):
            assert 'Length 1 = 16 mm' in t
            say('request again',w.rc('close'))
            t=snap(w,'secondprompt',True)
            assert 'Save changes before closing?' in t
            if guarded:
                node=re.findall(r'#([0-9a-f]+) button "Save" focusable',t)[-1]
                say(w.rc('ui','act','node='+node,'press','wait=1'))
                wait(w.ui,lambda t:'Saving ...' not in t,'second save complete')
            else:act(w,'Cancel')
        snap(w,'attempt',True)
        sk=save(w,'disk')
        act(w,'Finish Sketch')
        pick(w,'Extrude 3')
        u=wait(w.ui,lambda t:settled(t) and re.search('volume [0-9.]+ mm3',t),'extrude answer')
        snap(w,'volume',True,u)
        say('RESULT',mode,sk['constraints'][-2]['value'],re.findall('volume [0-9.]+ mm3',u),digest(w.path))
for arg in sys.argv[1:]:
    try:probe(arg)
    except Exception:traceback.print_exc()
