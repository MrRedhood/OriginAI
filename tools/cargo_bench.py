#!/usr/bin/env python3
"""One shared world per case; actual locally agreed delivery/refusal, repeat/save replay."""
import argparse,json,pathlib,subprocess
p=argparse.ArgumentParser();p.add_argument('--out',default='reports/v10-cargo.json');args=p.parse_args()
rows=[]
for n in (100,1000,10000):
    cmd=['target/release/examples/cargo_world',str(n),'10']
    a,b=[json.loads(subprocess.check_output(cmd,text=True,timeout=180)) for _ in range(2)]
    assert a['state_hash']==b['state_hash'] and all(r['save_load_hash_equal'] for r in (a,b))
    assert a['completed_day']==10 and a['proposed']>0 and sum(a['recorded_actual_status'].values())==a['proposed']
    if n>=1000:
        assert a['recorded_actual_status'].get('Delivered',0)>0 and a['recorded_actual_status'].get('ReceiverRefused',0)>0
        assert a['delivered'][2]==8*a['recorded_actual_status']['Delivered']
    rows.append({'first':a,'repeat':b,'repeat_equal':True})
out=pathlib.Path(args.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps({'host':'Linux x86_64; no physical Android','rows':rows},indent=2)+'\n')
print('v10 cargo repeated actual shared-world benchmark:',out)
