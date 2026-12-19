from checks5 import *
def repeat():
 for j in range(6):
  for h in [True,False]:
   probe('two-'+str(j)+'-'+str(h),heavy(200),mix,h,'value',True)
def moves():
 for act in ['wheel','predrag','offbutton','two','onbutton','splitbutton','touch','touchpan','orbit','pan','point','mousewheel','pointwheel','menu','menuwait','popup','close']:
  for h in [False,True]:probe(f'pressed-{act}-{h}',heavy(200) if act=='close' else twofile(),motion,h,act)
if __name__=='__main__':
 for mode in sys.argv[1:]:
  if mode=='mixed':repeat()
  elif mode=='more':moves()
  else:run_group(mode)
