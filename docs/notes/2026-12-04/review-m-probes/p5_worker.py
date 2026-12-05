import sys, json, re, shutil
sys.path.insert(0, '/private/tmp/claude-501/s/283008210176/scratchpad/reviewM/probes')
from four import *
# A build already on the worker when a row is pressed: the sheave's Revolve Cut, then at once the row Sketch 1.
path = WORK/'v5-worker.solid'; shutil.copy(ROOT/'demos/fixtures/v034-sheave.solid', path)
with opened(path, 'v5-worker') as w:
    w.settled(); w.press('Sketch 2'); w.press('Revolve Cut'); w.menu('Horizontal axis')
    w.press('Sketch 1'); print('row pressed at once ->', w.status(), flush=True)
    w.settled(); print('settled ->', w.status(), four(w, 'v5-worker'))
    d = w.save(); print('WORKER saved', [i['name'] for i in d['items']], flush=True)
    w.pressp('Cut 1'); print('cut volume', w.exact())
