#!/usr/bin/env python3
"""Actual same-world communal stock issuance and real consumption."""
import argparse,json,pathlib,platform,subprocess
p=argparse.ArgumentParser();p.add_argument('--large',action='store_true');p.add_argument('--out',default='reports/v18-rations.json');a=p.parse_args()
rows=[]
for n,days in [(1000,30),(10000,30),(10000,90)]+([(100000,30)] if a.large else []):
 cmd=['target/release/examples/rations_world',str(n),str(days)]
 x,y=[json.loads(subprocess.check_output(cmd,text=True,timeout=300)) for _ in range(2)]
 for r in [x,y]:
  assert r['completed_day']==days and r['save_load_hash_equal']
  assert all(0<=c<=issued for c,issued in zip(r['actual_consumed_food_raw_water_potable'],r['actual_issued_food_raw_water_potable']))
  assert r['retained_events']<=256 and r['ration_sites']<=r['actual_camps']
  if n>=10000:assert sum(r['actual_consumed_food_raw_water_potable'])>0
 assert x['state_hash']==y['state_hash'] and x['actual_consumed_food_raw_water_potable']==y['actual_consumed_food_raw_water_potable']
 rows.append({'first':x,'repeat':y,'repeat_equal':True})
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':platform.platform(),'physical_device':False,'rows':rows},indent=2)+'\n')
print('Actual shared-world communal rations:',out)
