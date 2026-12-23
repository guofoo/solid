from check import *
import csv
w=Path(os.environ['W']);s=w.parent
e=Path(os.environ['E'])/'tables'
def reviewed():
  rows={}
  for item in ['item2','item5']:
    for old in csv.DictReader((e/('trial-'+item+'.tsv')).open(),delimiter='\t'):
      case=old['case']
      if item=='item2':
        family,gap=case.split(' d=')
        gap=gap.split()[0]
      else:
        n,gap=case.rsplit('_d',1)
        family={'bool_cyl_strip':'bool_strip','far_100km_a150':'scalefar150','huge_10000':'scalehuge','mid_arc_dip':'dipfalse','mid_hole':'diptrue','mid_rect_notch':'mid_rect_notch Xy','mid_vnotch':'mid_vnotch Xy','slanted15':'slanted15 Xy','taper_2to5':'taper Xy','two_meeting_bar':'meeting2','two_meeting_plate':'meeting20'}.get(n)
        if n.startswith('oblique_a'):family='oblique'+n[9:]+'side'
        if n.startswith('tangent_arc_r'):family='arc'+n[13:]+'side'
      rows[family+' '+(format(float(gap),'.6f').rstrip('0') if float(gap) else '0')+' built']=(item,old)
  return rows
if __name__=='__main__':
 a=full(sys.argv[1]);ds=reviewed()
 for key,(item,r) in ds.items():
    if key not in a: print('missing',key);continue
    v=a[key]
    if r['route']!=v[0]:print(key,'route',r['route'],v[0])
    if r['route']=='exact' and v[0]=='exact' and abs(float(r['raw_v'])-float(v[2]))>1e-7: print(key,'diff',r['raw_v'],v[2])
 print(len(ds))
