#!/usr/bin/env python3
"""Real locally seeded flood events and settlements in shared world, no invented loss."""
import argparse,json,pathlib,subprocess
p=argparse.ArgumentParser();p.add_argument('--out',default='reports/v14-inundation.json');p.add_argument('--large',action='store_true');a=p.parse_args()
rows=[]
for n,days in [(1000,30),(10000,30),(10000,90)]+([(100000,30)] if a.large else []):
 cmd=['target/release/examples/inundation_world',str(n),str(days)]
 x,y=[json.loads(subprocess.check_output(cmd,text=True,timeout=180)) for _ in range(2)]
 assert x['state_hash']==y['state_hash'] and x['save_load_hash_equal'] and y['save_load_hash_equal'] and x['completed_day']==days
 if n>=10000:assert x['inundation_sites']>0 and x['inundation_days']>0,x
 for k in ['actual_food_spoiled','actual_crop_damage','actual_structure_wear']:assert x[k]>=0
 rows.append({'first':x,'repeat':y,'repeat_equal':True})
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':'Linux x86_64; not physical Android','rows':rows},indent=2)+'\n')
print('v14 inundation shared-world:',out)
