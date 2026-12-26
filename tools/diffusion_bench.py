#!/usr/bin/env python3
"""Repeat the actual shared-world research/migration/adoption fixture."""
import argparse,json,pathlib,platform,subprocess
p=argparse.ArgumentParser();p.add_argument('--out',default='reports/v20-diffusion.json');a=p.parse_args()
rows=[json.loads(subprocess.check_output(['target/release/examples/diffusion_world'],text=True,timeout=180)) for _ in range(2)]
for r in rows:
 assert r['adopted']==1 and r['actual_community_material_consumed']=={'stone':1,'fiber':1}
 assert r['migration_arrival_day']<r['demonstrated_day']<r['learned_day']<r['effective_day']
 assert r['future_real_survey']['required_days']==1 and r['future_real_survey']['returned_observation']
 assert r['split_budget_replay_equal'] and r['save_load_hash_equal']
assert rows[0]['adoption_hash']==rows[1]['adoption_hash']
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':platform.platform(),'physical_device':False,'rows':rows},indent=2)+'\n')
print('Actual diffusion repeat:',out)
