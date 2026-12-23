import subprocess,sys,os,pathlib
s=os.environ['S']
def clean():assert not subprocess.check_output(['git','status','--short'])
for key in sys.argv[1:]:
 clean()
 name={'tags':'mesh_engine','join':'mesh_engine','size':'exact/recipe','normal':'display','peel':'finish'}.get(key,'topology')
 p=pathlib.Path('crates/engine/src/'+name+'.rs')
 original=p.read_text()
 lines=original.splitlines(True)
 if key=='tags':
  lines[1057:1062]=['            return Ok(node);\n']
  lines[1005:1007]=['            csg::Op::Box { size: *size, radius: 0.0 }\n']
 elif key=='join':lines.insert(1349,'            let joined=push(graph,csg::Op::Tag{source:joined,tag:0})?;\n')
 elif key=='size':del lines[798:808]
 elif key=='chains':lines[129]='    let chains = feature_edges(mesh, CREASE_DEG);\n'
 elif key=='angle':lines[13]=lines[13].replace('0.05;', '30.0;')
 elif key=='normal':del lines[71:79]
 elif key=='peel':lines[665:669]=['    let untagged = source;\n']
 else:
  i=next(i for i,v in enumerate(lines) if 'Solid::'+key+' {' in v)
  if key=='Shell':lines[i-1]=lines[i-1].rstrip()+' => known_planar(solid),\n'
  del lines[i]
 new=''.join(lines)
 assert original!=new,key
 try:
  p.write_text(new)
  pathlib.Path(s+'/out-'+key+'.diff').write_bytes(subprocess.check_output(['git','diff']))
  args=['-p','solid-model','--test','planar_triangles','--test','scale_stock','--no-fail-fast']
  if key=='peel':args=['-p','solid-engine','--test','facet_table','--','every_body_of_triangles']
  if key in ['Pattern','Placed','Mirror','Rib','Chamfer','Shell','Boolean','normal']:
   extra=subprocess.run(['bash',s+'/run.sh','lib-'+key,'cargo','test','--release','--offline','-p','solid-engine','--lib'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
   print(key,extra.stdout[:320],flush=True)
  res=subprocess.run(['bash',s+'/run.sh','out-'+key,'cargo','test','--release','--offline']+args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
  print(key,res.returncode,res.stdout[:350],flush=True)
  data=pathlib.Path(s+'/out-'+key+'.log').read_text()
  if res.returncode and 'panicked at' not in data:sys.exit(1)
 finally:
  p.write_text(original)
  clean()
