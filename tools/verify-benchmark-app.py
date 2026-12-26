#!/usr/bin/env python3
"""Validate one fresh APK run; only exact duplicate logcat records are ignored."""
import argparse
import base64
import hashlib
import json
import re

ENTRY = re.compile(r'^\d\d-\d\d\s+\d\d:\d\d:\d\d\.\d+\s+(\d+)\s+\d+\s+I\s+OriginAIBench\s*:\s*(ORIGINAI_BENCHMARK_(?:REPORT_PART|REPORT|OK|FAIL))\s+(.*)$')


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify(lines, host, abi, api, pid, run_id):
    require(re.fullmatch(r'[0-9a-f]{32}', run_id), "invalid launch nonce")
    require(re.fullmatch(r'[1-9][0-9]*', str(pid)), "invalid launch PID")
    records = []
    # Duplicate buffers may print byte-identical *full* threadtime records.
    # A second timestamp/TID/PID/message is a separate event, never deduplicated.
    for line in dict.fromkeys(lines):
        if not re.search(r'ORIGINAI_BENCHMARK_(REPORT_PART|REPORT|OK|FAIL)\s', line):
            continue
        match = ENTRY.fullmatch(line)
        require(match is not None, f"malformed benchmark log entry: {line[:180]}")
        kind, payload = match[2], match[3]
        if kind == 'ORIGINAI_BENCHMARK_REPORT':
            nonce = json.loads(payload).get('run_id')
        else:
            nonce = re.match(r'run_id=([0-9a-f]{32})\s', payload)
            nonce = nonce[1] if nonce else None
        # Old emulator buffer entries may survive clear even across reinstall.
        # Ignore only records identifiable as another launch/process. A record
        # agreeing on either identity but contradicting the other is an error.
        if match[1] != str(pid) and nonce != run_id:
            continue
        require(match[1] == str(pid), f"launch nonce reported by unexpected PID {match[1]}")
        require(nonce == run_id, 'benchmark process emitted an unexpected launch nonce')
        records.append((kind, payload))
    kinds = [kind for kind, _ in records]
    require(records and kinds[-1]=='ORIGINAI_BENCHMARK_OK','missing final OK marker')
    if kinds==['ORIGINAI_BENCHMARK_REPORT','ORIGINAI_BENCHMARK_OK']:
        # Earlier harness compatibility: one full report.
        r=json.loads(records[0][1])
    else:
        require(2<=len(records)<=50 and all(k=='ORIGINAI_BENCHMARK_REPORT_PART' for k in kinds[:-1]),
                'expected one bounded fragment sequence, then OK')
        parts=[];digest=None;expected_total=len(records)-1
        for index,(_,payload) in enumerate(records[:-1],1):
            match=re.fullmatch(r'run_id=([0-9a-f]{32}) index=(\d+)/(\d+) sha256=([0-9a-f]{64}) data=([A-Za-z0-9+/=]{1,1800})',payload)
            require(match is not None and match[1]==run_id and int(match[2])==index and int(match[3])==expected_total,
                    'invalid, missing, reordered or duplicate report fragment')
            require(digest is None or digest==match[4],'fragment digest mismatch')
            digest=match[4];parts.append(match[5])
        raw=base64.b64decode(''.join(parts),validate=True)
        require(len(raw)<=65536 and hashlib.sha256(raw).hexdigest()==digest,'report digest or size mismatch')
        r=json.loads(raw)
    require(r.get('run_id') == run_id, 'report belongs to a different launch')
    require(records[-1][1] == f"run_id={run_id} abi={abi} hash={r.get('state_hash')}",
            'marker does not match launch/report')
    require(r['abi']==abi and r['device']['api']==api, 'wrong ABI/API')
    require(r['status']=='passed' and r['abi_version']==20 and host['abi_version']==20 and r['save_load_hash_equal'] is True,
            'benchmark did not successfully save/load')
    require((host['population_initial']==1000 and host['requested_days']==2 and host['scenario']=='synthetic_shared_region' or
             host['population_initial']==1 and 1<=host['requested_days']<=20 and host['scenario']=='synthetic_coastal_inundation' or
             host['population_initial']==76 and 1<=host['requested_days']<=100 and host['scenario']=='synthetic_medical_aid' or
             host['population_initial']==8 and host['requested_days']==2 and host['scenario']=='synthetic_autonomous_barter' or
             host['population_initial']==4 and host['requested_days']>1 and host['scenario']=='synthetic_communal_ration' or
             host['population_initial']>=12 and host['requested_days']>3 and host['scenario']=='synthetic_finite_shelter' or
             host['population_initial']==21 and host['requested_days']>4 and host['scenario']=='synthetic_survey_diffusion' or
             host['population_initial']==2 and host['requested_days']>1 and host['scenario']=='synthetic_observed_demand_cargo' or
             host['population_initial']==1 and host['requested_days']>1 and host['scenario']=='synthetic_work_proficiency' or
             host['population_initial']==4 and host['requested_days']>1 and host['scenario']=='synthetic_soil_care')
            and r['population_initial']==host['population_initial'] and r['requested_days']==host['requested_days']
            and r['scenario']==host['scenario'] and r['population']['completed_day']==r['requested_days'],
            'unexpected scenario/completed day')
    require(r['execution']['workers']==1 and r['simulation_finished'] and r['population']['pending_days']==0,
            'unfinished or incorrect worker count')
    require(r['state_hash']==host['state_hash'] and re.fullmatch('[a-f0-9]{64}',r['state_hash']),
            'deterministic hash mismatch')
    require(sum(r['population']['tiers'])==r['population']['living_entities'], 'LOD population mismatch')
    require(sum(r['fictional_disease_stages'])==r['population']['living_humans'], 'disease population mismatch')
    require(r['requested_record_limit']==0 and r['record_capacity']['lifetime_limit']==100000
            and r['record_capacity']['initial_limit']==100000 and r['record_capacity']['living_limit']==100000
            and r['record_capacity']['opted_in'] is False and r['record_capacity']['records']==r['population']['records']
            and r['record_capacity']['living']==r['population']['living_entities']
            and isinstance(r['cargo_job_records'],int) and r['cargo_job_records']>=0,
            'unexpected ABI20 capacity/cargo evidence')
    require(r['work_units']>0 and r['actor_steps']>0 and r['call_count']>0, 'no actual work')
    require(r['save_bytes']>0 and r['peak_rss_kib']>0, 'invalid save or memory data')
    require(r['persistence_format']=='OAI21D' and r['persistence_format_version']==21
            and host['persistence_format']=='OAI21D' and host['persistence_format_version']==21
            and r['raw_payload_kind']=='dictionary_json' and r['canonical_json_raw_bytes'] is None,
            'wrong persistence format; CI requires actual OAI21D')
    require(r['raw_payload_bytes']>0 and r['dictionary_wire_raw_bytes']==r['raw_payload_bytes']
            and r['save_bytes']==r['compressed_payload_bytes']+56,
            'dictionary envelope metrics do not reconcile')
    require(r['settlement_autonomy_requested']==0 and r['settlement_autonomy_enabled']==0
            and r['lifecycle_save_load_equal'] is True
            and r['settlement_lifecycle']==host['settlement_lifecycle']
            and set(r['settlement_lifecycle'])=={'occupied','vacant','abandoned'}
            and all(type(n) is int and n>=0 for n in r['settlement_lifecycle'].values()),
            'unexpected settlement autonomy or lifetime lifecycle evidence')
    require(r['inundation_save_load_equal'] is True and r['inundation_record_count']==host['inundation_record_count']
            and type(r['inundation_record_count']) is int and r['inundation_record_count']>=0,
            'inundation record count or persistence mismatch')
    if r['scenario']=='synthetic_coastal_inundation':
        coast=r['coastal_inundation']
        require(coast==host['coastal_inundation'] and r['inundation_record_count']==1
                and coast['food_conserved'] is True and coast['initial_food']==70
                and coast['remaining_food']+coast['storage_spoiled_total']==70
                and 0<coast['inundation_food_spoiled_total']<=coast['storage_spoiled_total']
                and coast['storm_day']==r['requested_days'] and 1<=coast['severity']<=3 and coast['affected_days']==1,
                'coastal inundation evidence or food conservation mismatch')
    else:
        require(r['coastal_inundation'] is None, 'unexpected coastal fixture in default scenario')
    require(r['medical_aid_save_load_equal'] is True and r['medical_aid']==host['medical_aid']
            and all(type(r['medical_aid'][k]) is int and r['medical_aid'][k]>=0 for k in ('total','retained','donors','oldest_event','newest_event')),
            'medical aid summary or persistence mismatch')
    if r['scenario']=='synthetic_medical_aid':
        aid=r['medical_aid_event']
        require(aid==host['medical_aid_event'] and r['medical_aid']['total']>0 and r['medical_aid']['retained']>0
                and aid['id']==r['medical_aid']['newest_event'] and aid['day']==r['requested_days']
                and aid['donor']!=aid['patient'] and aid['medicine_owned_before']>=2
                and (aid['injury_before']>=24 or aid['illness_before']>=24)
                and aid['donor_total_aid']>0 and aid['medicine_used']>0,
                'medical aid event differs from actual host fixture or lacks a real medicine-use record')
    else:
        require(r['medical_aid_event'] is None, 'unexpected detailed medical fixture in default/coastal scenario')
    require(r['auto_barter_save_load_equal'] is True and r['auto_barter']==host['auto_barter']
            and all(type(r['auto_barter'][k]) is int and r['auto_barter'][k]>=0 for k in
                    ('enabled','proposed','distinct_makers','pending','accepted','closed_without_exchange','history_limit'))
            and r['auto_barter']['history_limit']==10000,
            'autonomous barter summary or persistence mismatch')
    if r['scenario']=='synthetic_autonomous_barter':
        trade=r['autonomous_barter_offer']
        require(trade==host['autonomous_barter_offer'] and r['auto_barter']['enabled']==1
                and r['auto_barter']['proposed']==1 and r['auto_barter']['accepted']==1 and r['auto_barter']['pending']==0
                and trade['autonomous'] is True and trade['accepted'] is True and trade['resources_conserved'] is True
                and trade['maker']==6 and trade['receiver']==7 and trade['posted_day']==1 and trade['resolved_day']==2
                and trade['offered_asset']==2 and trade['requested_asset']==3 and trade['offered_amount']==trade['requested_amount']==1
                and [trade['maker_wood'],trade['maker_stone'],trade['receiver_wood'],trade['receiver_stone']]==[5,1,1,5],
                'autonomous barter result or conservation mismatch')
    else:
        require(r['autonomous_barter_offer'] is None and r['auto_barter']['enabled']==0,
                'unexpected detailed barter fixture or enabled barter mode')
    require(r['ration_save_load_equal'] is True and r['ration']==host['ration']
            and all(type(r['ration'][k]) is int and r['ration'][k]>=0 for k in ('enabled','settlements','retained','oldest_event','newest_event'))
            and all(isinstance(r['ration'][k],list) and len(r['ration'][k])==3 and all(type(x) is int and x>=0 for x in r['ration'][k]) for k in ('issued','consumed')),
            'communal ration summary or persistence mismatch')
    if r['scenario']=='synthetic_communal_ration':
        ration=r['communal_ration_event']
        require(ration==host['communal_ration_event'] and r['ration']['enabled']==1
                and r['ration']['issued'][2]==1 and r['ration']['consumed'][2]==1 and ration['consumed'] is True
                and ration['kind']==3 and ration['day']==r['requested_days']==ration['setup_days']+1
                and ration['manufactured_units']==2 and ration['stock_before']==ration['unreserved_before']==1
                and ration['unreserved_after']==0 and ration['sanitation_reserved']+ration['sanitation_spent']==1
                and ration['potable_consumed_after']==ration['potable_consumed_before']+1
                and ration['processed_water_used_total']==ration['potable_consumed_after']+ration['sanitation_spent']
                and ration['reserve_conserved'] is True and ration['setup_work']>0 and ration['setup_calls']>0,
                'communal ration or reserved stock accounting mismatch')
    else:
        require(r['communal_ration_event'] is None and r['ration']['enabled']==0,
                'unexpected communal ration scenario or enabled policy')
    require(r['finite_shelter_save_load_equal'] is True and r['finite_shelter']==host['finite_shelter']
            and all(type(r['finite_shelter'][k]) is int and r['finite_shelter'][k]>=0 for k in ('enabled','sites','total_protected_days')),
            'finite shelter summary or persistence mismatch')
    if r['scenario']=='synthetic_finite_shelter':
        shelter=r['finite_shelter_site']
        require(shelter==host['finite_shelter_site'] and r['finite_shelter']['enabled']==1 and r['finite_shelter']['sites']==1
                and shelter['built'] is True and shelter['accepted_invites']==8 and shelter['spawn_attempts']>=8
                and r['population_initial']==shelter['baseline_people']+shelter['spawn_attempts']
                and shelter['observed_days']==3 and shelter['setup_days']+3==r['requested_days']
                and 0<shelter['claims']<=4 and shelter['unique_claims_within_capacity'] is True
                and len(set(shelter['actors'][:shelter['claims']]))==shelter['claims']
                and all(shelter['actors'][i]>0 and i<shelter['capacity_at_claim'][i]<=4 for i in range(shelter['claims']))
                and shelter['total_protected_days']==r['finite_shelter']['total_protected_days']==12
                and shelter['capacity']<=4 and shelter['used_today']==0 and shelter['remaining']==shelter['capacity']
                and shelter['setup_work']>0 and shelter['setup_calls']>0,
                'finite shelter capacity or genuine build/protection evidence mismatch')
    else:
        require(r['finite_shelter_site'] is None and r['finite_shelter']['enabled']==0,
                'unexpected finite shelter scenario or enabled policy')
    require(r['survey_diffusion_save_load_equal'] is True and r['survey_diffusion']==host['survey_diffusion']
            and all(type(r['survey_diffusion'][k]) is int and r['survey_diffusion'][k]>=0 for k in
                    ('enabled','sites','pending','adopted','attempts','refusals','closed')),
            'survey diffusion summary or persistence mismatch')
    if r['scenario']=='synthetic_survey_diffusion':
        diff=r['survey_diffusion_site']
        require(diff==host['survey_diffusion_site'] and r['survey_diffusion']['enabled']==1 and r['survey_diffusion']['adopted']==1
                and diff['source']!=diff['destination'] and diff['research']>0 and diff['carrier']!=diff['learner']
                and diff['source_learned_day']<=diff['migration_started']<diff['arrived_day']<diff['demonstrated_day']<diff['learned_day']
                and diff['effective_day']==diff['learned_day']+1 and diff['learned_day']==r['requested_days']
                and diff['traversed']>0 and diff['stone_before']==diff['fiber_before']==2 and diff['stone_after']==diff['fiber_after']==1
                and diff['survey_days_before']==2 and diff['survey_days_after']==1 and diff['original_local_research'] is False
                and diff['material_conserved'] is True and diff['setup_days']>0 and diff['setup_calls']>0 and diff['setup_work']>0,
                'survey research provenance/materials/effective-day evidence mismatch')
    else:
        require(r['survey_diffusion_site'] is None and r['survey_diffusion']['enabled']==0,
                'unexpected survey diffusion fixture or enabled policy')
    require(r['demand_cargo_save_load_equal'] is True and r['demand_cargo']==host['demand_cargo']
            and all(type(r['demand_cargo'][k]) is int and r['demand_cargo'][k]>=0 for k in
                    ('enabled','contacts','offers','pending','delivered','closed_without_delivery'))
            and len(r['demand_cargo']['credited'])==6 and all(type(x) is int and x>=0 for x in r['demand_cargo']['credited']),
            'observed demand cargo summary or persistence mismatch')
    if r['scenario']=='synthetic_observed_demand_cargo':
        d=r['observed_demand_delivery']
        require(d==host['observed_demand_delivery'] and r['demand_cargo']['enabled']==1 and r['demand_cargo']['contacts']>0
                and r['demand_cargo']['offers']==1 and r['demand_cargo']['delivered']==1 and r['demand_cargo']['pending']==0
                and d['source']!=d['destination'] and d['observer']!=d['peer'] and d['task']>0 and d['job']>0
                and 0<d['observed_day']<d['posted_day']<d['delivered_day']==d['credited_day']==r['requested_days']
                and d['resource']==2 and d['amount']==d['credited']==4 and r['demand_cargo']['credited'][2]==4
                and d['task_progress_after']>=d['task_progress_before']+4
                and d['destination_wood_after']>=d['destination_wood_before']+4
                and d['delivered'] is True and d['matching_task_credit'] is True
                and d['setup_days']>0 and d['setup_work']>0 and d['setup_calls']>0,
                'observed demand cargo or matching task credit mismatch')
    else:
        require(r['observed_demand_delivery'] is None and r['demand_cargo']['enabled']==0,
                'unexpected observed demand cargo fixture or enabled policy')
    require(r['work_proficiency_save_load_equal'] is True and r['work_proficiency']==host['work_proficiency']
            and all(type(r['work_proficiency'][k]) is int and r['work_proficiency'][k]>=0 for k in ('enabled','profiles'))
            and all(len(r['work_proficiency'][k])==5 and all(type(x) is int and x>=0 for x in r['work_proficiency'][k]) for k in ('days','work','bonus')),
            'work proficiency summary or persistence mismatch')
    if r['scenario']=='synthetic_work_proficiency':
        p=r['work_proficiency_comparison']; hp=host['work_proficiency_comparison']
        # Wall-clock control duration is measured independently on each host/ABI.
        require({k:v for k,v in p.items() if k!='generic_control_ns'}=={k:v for k,v in hp.items() if k!='generic_control_ns'}
                and type(p['generic_control_ns']) is int and p['generic_control_ns']>0
                and r['work_proficiency']['enabled']==1 and r['work_proficiency']['profiles']==1 and r['work_proficiency']['bonus'][0]==1
                and p['prior_real_jobs']==3 and p['craft_days_before']==p['craft_work_before']==6
                and p['craft_days_after']==7 and p['craft_work_after']==8 and p['last_units']==2
                and p['experienced_completed_day']==r['requested_days']==p['setup_days']+1
                and p['generic_completed_day']==p['experienced_completed_day']+1
                and p['tool_uses_before']==p['tool_uses_after']+1 and p['generic_tool_uses_after']==p['tool_uses_after']
                and p['wood_processed_delta']==2 and p['split_timber_created']==1 and p['same_inputs_cost_and_outputs'] is True
                and p['setup_work']>0 and p['setup_calls']>0 and p['generic_control_calls']>0 and p['generic_control_work']>0,
                'work-proven proficiency speed or unchanged resource cost evidence mismatch')
    else:
        require(r['work_proficiency_comparison'] is None and r['work_proficiency']['enabled']==0,
                'unexpected work proficiency fixture or enabled policy')
    require(r['soil_save_load_equal'] is True and r['soil_care']==host['soil_care']
            and all(type(r['soil_care'][k]) is int and r['soil_care'][k]>=0 for k in
                    ('enabled','sites','harvests','depleted','natural_recovered','compost_used','compost_recovered')),
            'soil care summary or persistence mismatch')
    if r['scenario']=='synthetic_soil_care':
        sc=r['soil_comparison']; hc=host['soil_comparison']
        require({k:v for k,v in sc.items() if k!='control_ns'}=={k:v for k,v in hc.items() if k!='control_ns'}
                and type(sc['control_ns']) is int and sc['control_ns']>0 and r['soil_care']['enabled']==1 and r['soil_care']['harvests']==2
                and sc['first_yield']==sc['control_first_yield'] and sc['second_yield']<sc['control_second_yield']
                and sc['second_fertility']<sc['control_second_fertility'] and sc['second_health']==sc['control_second_health']
                and sc['second_planted']==sc['control_second_planted'] and sc['second_harvest_day']==sc['control_second_harvest_day']
                and sc['before_amendment']<sc['after_amendment']<=sc['base_fertility'] and sc['amendments_after']>sc['amendments_before']
                and sc['amender']>0 and 0<sc['amend_gain']<=6 and sc['compost_produced']==2
                and sc['waste_used_after']==sc['waste_used_before']+2
                and sc['compost_used_after']==sc['compost_used_before']+sc['amendments_after']-sc['amendments_before']
                and sc['material_conserved'] is True and sc['setup_work']>0 and sc['control_work']>0,
                'paired crop yield/fertility or compost conservation evidence mismatch')
    else:
        require(r['soil_comparison'] is None and r['soil_care']['enabled']==0,
                'unexpected soil fixture or enabled policy')
    # Raw encoded JSON is deterministic. Compressed bytes/container size may
    # differ with the host/Android zlib implementation, so each actual stream
    # is checked above against its own envelope and validated reload.
    require(r['raw_payload_bytes']==host['raw_payload_bytes']==host['dictionary_wire_raw_bytes'],
            'actual dictionary raw size does not match host oracle')
    require(0<r['p50_ns']<=r['p95_ns']<=r['p99_ns']<=r['max_ns'], 'invalid quantiles')
    for k in ('simulation_ns','total_ns','total_cpu_ns','save_total_ns','load_ns'):
        require(isinstance(r[k],int) and (r[k]>=0 if k=='total_cpu_ns' else r[k]>0), f'invalid timing: {k}')
    return r


def main():
    p=argparse.ArgumentParser()
    for name in ('log','report','host','abi'):
        p.add_argument(name)
    p.add_argument('api',type=int)
    p.add_argument('pid',type=int)
    p.add_argument('run_id')
    a=p.parse_args()
    with open(a.log) as f: lines=f.read().splitlines()
    with open(a.host) as f: host=json.load(f)
    r=verify(lines,host,a.abi,a.api,a.pid,a.run_id)
    with open(a.report,'w') as f: json.dump(r,f,indent=2);f.write('\n')
    print('APK benchmark passed:',a.abi,'API',a.api,r['state_hash'])

if __name__=='__main__': main()
