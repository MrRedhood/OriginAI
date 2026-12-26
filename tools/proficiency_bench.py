#!/usr/bin/env python3
"""Actual paired processing work comparison, not mass throughput."""
import argparse,json,pathlib,platform,subprocess
p=argparse.ArgumentParser();p.add_argument('--out',default='reports/v22-proficiency.json');a=p.parse_args()
rows=[json.loads(subprocess.check_output(['target/release/examples/proficiency_world'],text=True,timeout=180)) for _ in range(2)]
for r in rows:
 assert r['all_processing_totals_and_goods_equal'] and r['save_load_hash_equal'] and r['split_budget_replay_equal']
 assert r['trained_elapsed_days']<r['generic_elapsed_days'] and r['trained_bonus_units'][0]>0
 assert r['tool_uses_after_both']+1==r['tool_uses_before']
 assert r['trained_actual_days_before'][0]>=6 and sum(r['trained_actual_days_before'][1:])==0
assert rows[0]['state_hash']==rows[1]['state_hash']
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':platform.platform(),'physical_device':False,'rows':rows},indent=2)+'\n')
print('Actual processing proficiency repeat:',out)
