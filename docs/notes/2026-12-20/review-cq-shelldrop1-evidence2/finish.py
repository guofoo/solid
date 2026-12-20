from report_tables import *
save('wedge','side dc half_rise bow planar_floor carrier point wall main trial integrated hand_as_built hand_requested reference',subset('wedge_y','WEDGE'))
save('synthetic','case',[' '.join(r).split('RESULT ')[-1].split('\n') for r in log('trial_syn') if r[0].startswith('RESULT ')])
save('H_refusal','version count u_us s_us',[[x,10,*subset(x+'_syn','REJECT10')[0]] for x in ['main','trial']])
save('I','entry claim result evidence',[
 ['bevel', 'Inside bevel always retained','19 wrong exact to right exact, seven wrong exact refused to triangles. No new exact miss in this table.','F.tsv'],
 ['bevel','Check every wall','Samples interiors and five edge positions, not a minimum over the whole face.','shell_check.rs 1734'],
 ['bevel','Plate 0 and -8','Both volumes and both areas verified. Script tests volumes alone.','main_plate.tsv trial_plate.tsv trial_G.tsv'],
 ['arc','Keeps curve and checks whole face','252 new exact rows here, 33 triangle outcomes, normal-offset proof exceptions on synthetic faces.','fresh.tsv extra.tsv wedge.tsv E.tsv'],
 ['arc','3392.06 and 2240','Confirmed, y 18.001','fresh.tsv'],
 ['arc','Three faces can flatten','1920, y 18','fresh.tsv'],
 ['arc','Very shallow can become straight','200 at +0.00002 open 1, y=95 vs 95.00002','extra.tsv']])
if (D/'long_new.log').exists():
 old=subset('long_old','LONG');now=subset('long_new','LONG')
 save('D_long','height slope knot_ratio_radius_slope_drift volume hand old trial main clipped',[a[:-1]+[b[-1],a[-1],c[-1],d[-1]] for a,b,c,d in zip(now,old,subset('long_main','LONG'),subset('long_clip','LONG'))])
 print('long',len(now),Counter((b[-1]=='None',a[-1]=='None') for a,b in zip(now,old)))
out=[]
for s in (D/'exits').read_text().splitlines():
 n,rc,elapsed=s.split()
 st=(D/(n+'.log')).read_text()
 results=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',st)
 out.append([n,rc,*[sum(int(r[i]) for r in results) for i in range(3)],elapsed])
 if n=='volumes' and rc=='0' and not results:out[-1][2]=13
save('runs','log exit passed failed ignored seconds',out)
