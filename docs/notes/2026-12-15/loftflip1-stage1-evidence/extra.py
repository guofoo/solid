import subprocess,pathlib
p=pathlib.Path(__file__).parent
b=pathlib.Path('target/release/build')
args=['rustc','--edition=2021','-O',str(p/'extra.rs'),'-o',str(p/'extra')]
for directory in b.glob('*/*/out'):
 args+=['-L','dependency='+str(directory)]
for crate in ['solid-model','solid-engine']:
 lib=next((b/crate/('fbca92f07383d737' if crate=='solid-model' else '9d73046947462be2')).glob('out/*.rlib'))
 print(lib)
 args+=['--extern',crate.replace('-','_')+'='+str(lib)]
raise SystemExit(subprocess.call(args))
