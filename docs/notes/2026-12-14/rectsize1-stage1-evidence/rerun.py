from grid import *
for name in sys.argv[1:] or ['K-mirror']+[k+'-'+h for k in keys for h in holds if (not (k in ['CU','CV','D'] and h in ['opposite','H','V'])) and not (parts/(k+'-'+h)/'result.json').exists()]:
 try:measure(*name.split('-'))
 except Exception: print('FAIL',name,traceback.format_exc(),flush=True)
