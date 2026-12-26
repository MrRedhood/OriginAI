#!/usr/bin/env python3
"""Real optional autonomous settlement formation and membership, one world each."""
import argparse,json,pathlib,subprocess
p=argparse.ArgumentParser();p.add_argument('--out',default='reports/v12-settlement-autonomy.json');args=p.parse_args()
rows=[]
for n in (100,1000,10000):
 for days in (30,90):
  cmd=['target/release/examples/settlement_autonomy_world',str(n),str(days)]
  a,b=[json.loads(subprocess.check_output(cmd,text=True,timeout=180)) for _ in range(2)]
  assert a['state_hash']==b['state_hash'] and a['save_load_hash_equal'] and b['save_load_hash_equal']
  assert a['completed_day']==days and a['actual_autonomous_foundings']>0
  assert a['actual_autonomous_foundings']==a['occupied']+a['vacant']+a['abandoned']
  assert a['actual_members']<=a['living']
  rows.append({'first':a,'repeat':b,'repeat_equal':True})
out=pathlib.Path(args.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':'Linux x86_64; no physical Android','rows':rows},indent=2)+'\n')
print('v12 autonomous settlement benchmark repeated:',out)
