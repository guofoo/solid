exec((__import__('pathlib').Path(__file__).parent/'custom.py').read_text().rsplit('if __name__',1)[0])
draw=face+chain(['10 0','5 0','5 90','15 180','5 270'])
for k in sys.argv[1:]:
 if k=='dim':
  f=execute('directed',draw+['Length 2 = 5 mm','Delete','Pick',('pix',976,451),('pix',1055,512,True),'Dimension',fin,ex],'Union 1',again=False)
  continue
 if k=='point':
  f=execute('rightbottom',draw+['Length 2 = 5 mm','Delete','Pick',('pix',976,530),('pix',1055,512,True),'Dimension',fin,ex],'Union 1',again=False)
  continue
 name,width=k.split('-'); f=file(name)
 for p in ('old','new'):test(k,f,p,width)
 tag=r/'windows'/('old-follow-'+k)/('follow-'+k+'.solid')
 for p in ('old','new'):
  with ArcWindow(p,'reread-'+k,tag) as v:
   t=ready(v);print('REREAD',p,k,bar(t),treerows(t));result(v);save(v);print('UNCHANGED',p,k,tag.read_bytes()==v.path.read_bytes())
