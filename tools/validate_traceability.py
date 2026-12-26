#!/usr/bin/env python3
"""Verify approved 200-module catalog identity and explicit evidence fields.
This validates the ledger, not implementation claims themselves.
"""
import argparse,csv,hashlib,json,pathlib,collections
p=argparse.ArgumentParser();p.add_argument('--out',default='reports/traceability.json');a=p.parse_args()
source=pathlib.Path('docs/requirements-traceability.csv')
with source.open(newline='') as f:rows=list(csv.DictReader(f))
assert len(rows)==200 and [r['ID'] for r in rows]==[f'SIM-{n:04d}' for n in range(1,201)]
canonical=[[r[k] for k in ('ID','canonical_simulation','required_behavior','canonical_distant_approximation')] for r in rows]
digest=hashlib.sha256(json.dumps(canonical,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
# Exact unchanged approved catalog fields observed in initial v0.5 and all subsequent versions.
assert digest=='e5990427c23299572831a11c168d998e35603af5adb9f14d6b6c2494f2775f92', 'canonical catalog changed'
allowed={'Not implemented','In progress','Partially implemented','Implemented but unverified','Implemented and verified','Blocked','Deferred with justification'}
for r in rows:
 assert r['status'] in allowed and r['dependencies'].strip() and r['outstanding_limitations'].strip(),r['ID']
 if r['status'] in {'Partially implemented','Implemented and verified','Implemented but unverified'}:
  for k in ('implementation_location','simulation_lod_support','persistence_support','automated_tests','verification_evidence','outstanding_limitations'):
   assert r[k].strip(),(r['ID'],k)
out=pathlib.Path(a.out);out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(json.dumps({'approved_modules':200,'canonical_fields_sha256':digest,'status_counts':dict(sorted(collections.Counter(r['status'] for r in rows).items())),'scope':'ledger structure/status fields, not independent functional verification'},indent=2)+'\n')
print('Approved 200-module traceability ledger structurally valid:',out)
