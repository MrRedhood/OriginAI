#!/usr/bin/env python3
"""Actual constructed communal shelter, measured daily claims, deterministic shared-world replay."""
import argparse,json,pathlib,platform,subprocess
p=argparse.ArgumentParser();p.add_argument('--large',action='store_true');p.add_argument('--out',default='reports/v19-shelter.json');a=p.parse_args()
rows=[]
for n,prep,days in [(1000,30,10),(10000,30,10)]+([(100000,30,10)] if a.large else []):
 cmd=['target/release/examples/shelter_world_v16',str(n),str(prep),str(days)]
 x,y=[json.loads(subprocess.check_output(cmd,text=True,timeout=300)) for _ in range(2)]
 for r in [x,y]:
  assert r['completed_day']==prep+days and r['save_load_hash_equal']
  assert 0<r['actual_built_at_policy_start']<=r['actual_projects_posted']<=r['actual_camps']
  assert r['actual_capacity_at_start']<=4*r['actual_built_at_policy_start']
  assert 0<r['actual_protected_person_days']<=4*r['actual_camps']*days
  assert r['latest_day_claims']<=4*r['actual_camps']
 assert x['state_hash']==y['state_hash'] and x['actual_protected_person_days']==y['actual_protected_person_days']
 rows.append({'first':x,'repeat':y,'repeat_equal':True})
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':platform.platform(),'physical_device':False,'rows':rows},indent=2)+'\n')
print('Actual built shelter shared-world:',out)
