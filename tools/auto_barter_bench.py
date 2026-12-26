#!/usr/bin/env python3
"""Actual deterministic local offer/acceptance benchmark; complementary synthetic stocks are explicit."""
import argparse,json,pathlib,platform,subprocess
p=argparse.ArgumentParser();p.add_argument('--large',action='store_true');p.add_argument('--out',default='reports/v17-auto-barter.json');a=p.parse_args()
rows=[]
for n,days in [(1000,30),(10000,30),(10000,90)]+([(100000,30)] if a.large else []):
 cmd=['target/release/examples/auto_barter_world',str(n),str(days)]
 x,y=[json.loads(subprocess.check_output(cmd,text=True,timeout=300)) for _ in range(2)]
 for r in [x,y]:
  assert r['completed_day']==days and r['save_load_hash_equal']
  assert r['actual_autonomous_offers']==r['actual_accepted']+r['closed_without_exchange']+r['pending']
  assert r['actual_autonomous_offers']<=r['history_limit'] and r['distinct_makers']<=r['actual_autonomous_offers']
  assert r['actual_accepted']>0
 assert x['state_hash']==y['state_hash'] and x['actual_accepted']==y['actual_accepted']
 rows.append({'first':x,'repeat':y,'repeat_equal':True})
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':platform.platform(),'physical_device':False,'rows':rows},indent=2)+'\n')
print('Actual autonomous barter shared-world:',out)
