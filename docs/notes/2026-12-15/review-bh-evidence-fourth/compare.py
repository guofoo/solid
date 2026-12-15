from pathlib import Path
import hashlib,collections,json
root=Path(__file__).resolve().parent/'windows'
checks=collections.defaultdict(collections.Counter)
def pair(group,x,y):
    def read(name):
        b=(root/name/'disk.solid').read_bytes()
        return b,hashlib.sha256(b).hexdigest()
    try:
        a,m=read(x)
        b,n=read(y)
        status='equal' if a==b else 'different'
        print(group,status,x,y,m,n)
    except FileNotFoundError:
        status='missing'
        print(group,status,x,y)
    checks[group][status]+=1
for k in ('clean','unsaved'):
    for i in (1,2):pair('close','request-'+k+'-0',f'request-{k}-{i}')
for h in ('Undo','Redo'):
    for i,j,n in ((1,2,0),(2,2,0),(2,2,1),(2,3,0)):
        pair('triangles',f'triangle-trial-{h}-0-{j}-0',f'triangle-trial-{h}-{i}-{j}-{n}')
for name in ('field','dimension'):
    for i in (1,2):
        for j in (1,2,3):
            pair('labels',f'label-{name}-0-{j}', 'proof-2-field-2-2' if (name,i,j)==('field',2,2) else f'label-{name}-{i}-{j}')
pair('choice','choice-control-trial','choice-early-trial')
for k in ('converted','along','on','equal'):
    pair('width',f'width-{k}-trial-True',f'width-{k}-trial-False')
    pair('width-main',('actual-' if k=='equal' else 'checked-')+f'width-{k}-main-True',f'width-{k}-trial-False')
for k in ('near','third','far','widget','half','below','above','four','five'):
    typ='rerun' if k=='widget' else 'timing'
    pair('timing',f'{typ}-trial-{k}-False',f'{typ}-trial-{k}-True')
    pair('timing-main',f'{typ}-trial-{k}-False',f'checked-{typ}-main-{k}-False')
for k in ('third','far','half','another'):pair('part',f'inspect-trial-{k}',f'inspect-main-{k}')
for d in (1,2,3):pair('keyboard',f'quick-trial-double{d}-ctrl',f'quick-trial-double{d}-Return')
for k in ('Return','Save','tab'):pair('nonpress',f'nonpress-trial-double-ctrl',f'nonpress-trial-double-{k}')
for t in ('remote','event'):
    for n in range(3):pair('miss-'+t,f'fixed-trial-control-{n}-{t}-Undo-839',f'fixed-trial-far-{n}-{t}-Undo-839')
    for n in range(2):pair('extra-'+t,f'reverse-trial-control-{n}-{t}-Undo-856',f'reverse-trial-near-{n}-{t}-Undo-856')
pair('redo','fixed-trial-control-0-event-Redo-839','fixed-trial-far-0-event-Redo-839')
for b in ('trial','main'):
    for k in ('button','key'):
        for t in ('now','now2','now3'):pair('live-'+b+'-'+k,('savelive-' if k=='button' else 'live-')+f'{b}-{k}-wait',('savelive-' if k=='button' else 'live-')+f'{b}-{k}-{t}')
for b in ('probe','probe-out'):
    for k in ('marked','large'):pair(b,f'held-{b}-{k}-True',f'held-{b}-{k}-False')
for b in ['trial','main']:
    for method in ['omit','mouse']:
        for n in ['now','now2','now3']:
            pair('repeat-'+b+'-'+method,'repeat-'+b+'-'+method+'-wait','repeat-'+b+'-'+method+'-'+n)
for route in ['repeat-main-omit','repeat-main-mouse','savelive-main-button']:
    for n in ['now','now2','now3']:pair('current-'+route,'current-'+route+'-wait','current-'+route+'-'+n)
pair('current-equal','width-equal-trial-True','current-actual-width-equal-main-True')
for g,c in checks.items():print('TOTAL',g,dict(c))
