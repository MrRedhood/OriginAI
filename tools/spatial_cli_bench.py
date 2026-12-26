#!/usr/bin/env python3
"""Actual process-level spatial CLI resume, persistence and budget replay."""
import argparse,json,pathlib,subprocess,tempfile,time
p=argparse.ArgumentParser()
p.add_argument('--population',type=int,default=1000)
p.add_argument('--days',type=int,default=30)
p.add_argument('--out',default='reports/v15-spatial-cli.json')
a=p.parse_args()
assert 1<=a.population<=100000 and 1<=a.days<=365
cli=pathlib.Path('target/release/originai-cli').absolute()
def call(cmd,*args):
 start=time.monotonic_ns()
 r=subprocess.run([str(cli),cmd,'--version','12',*map(str,args)],check=True,text=True,capture_output=True,timeout=120)
 return json.loads(r.stdout),time.monotonic_ns()-start
with tempfile.TemporaryDirectory() as d:
 d=pathlib.Path(d);initial=d/'initial.oai';split=d/'split.oai';whole=d/'whole.oai'
 created,t0=call('spatial-create','--seed',12345,'--scenario','synthetic_region','--count',a.population,'--settlement-autonomy',1,'--format','compact','--output',initial)
 full,tf=call('spatial-advance','--input',initial,'--days',a.days,'--budget',4294967295,'--format','compact','--output',whole)
 assert full['pending_days']==0 and full['completed_day']==a.days
 source=initial;queued=a.days;steps=[]
 for _ in range(10000):
  report,ns=call('spatial-advance','--input',source,'--days',queued,'--budget',4096,'--format','compact','--output',split)
  steps.append({'report':report,'process_ns':ns});source=split;queued=0
  if report['pending_days']==0:break
 assert steps[-1]['report']['pending_days']==0
 checked,tv=call('spatial-validate','--input',split)
 assert checked['state_hash']==full['state_hash']==steps[-1]['report']['state_hash']
 assert checked['completed_day']==a.days and whole.read_bytes()==split.read_bytes()
 result={'physical_device':False,'population_initial':a.population,'days':a.days,'create':created,'create_ns':t0,'whole':full,'whole_process_ns':tf,'budgeted_calls':len(steps),'budgeted_process_ns':sum(x['process_ns'] for x in steps),'steps':steps,'validation_ns':tv,'snapshot_bytes':split.stat().st_size,'exact_snapshot_equal':True}
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps(result,indent=2)+'\n')
print('Actual CLI repeated shared-world:',out)
