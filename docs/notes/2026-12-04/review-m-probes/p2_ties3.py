import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from mw import *
# The point tied to the box's front edge, the box made 40 deep: a Hole at the sketch's points lands where?
path = WORK/'ties3.solid'; shutil.copy(WORK/'ties2.solid' if (WORK/'ties2.solid').exists() else WORK/'ties.solid', path)
with opened(path, 'ties3') as w:
    w.settled(); w.press('Box 1'); print('box', re.findall(r'text_field ="([^"]*)"', w.ui())[:5], w.texts('centre'))
    w.press('Sketch 1'); w.press('Hole'); w.settled(); print('hole ->', w.status())
    w.pressp('Hole 1'); print('hole volume', w.exact(), w.texts('centre'), flush=True)
    d = w.save(); print('saved', [(i['name'], i.get('hole')) for i in d['items'] if i.get('hole')], flush=True)
