#!/usr/bin/env python3
"""Actual shared-world voluntarily provided and consumed fictional medicine."""
import argparse,json,pathlib,platform,subprocess
p=argparse.ArgumentParser();p.add_argument('--large',action='store_true');p.add_argument('--out',default='reports/v16-medical-aid.json');a=p.parse_args()
rows=[]
for n,days in [(1000,30),(10000,30),(10000,90)]+([(100000,30)] if a.large else []):
 cmd=['target/release/examples/medical_aid_world',str(n),str(days)]
 x,y=[json.loads(subprocess.check_output(cmd,text=True,timeout=300)) for _ in range(2)]
 assert x['completed_day']==days and y['completed_day']==days and x['save_load_hash_equal'] and y['save_load_hash_equal']
 assert x['state_hash']==y['state_hash'] and x['actual_medical_assistance']==y['actual_medical_assistance']
 assert x['retained_events']<=256 and x['actual_distinct_donors']<=x['actual_medical_assistance']
 if n>=10000:assert x['actual_medical_assistance']>0
 rows.append({'first':x,'repeat':y,'repeat_equal':True})
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':platform.platform(),'physical_device':False,'rows':rows},indent=2)+'\n')
print('Actual shared-world medical aid:',out)
