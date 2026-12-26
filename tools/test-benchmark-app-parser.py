#!/usr/bin/env python3
"""Isolated parser regression. Inputs are synthetic wrappers, not benchmark evidence."""
import json
import base64
import hashlib
import unittest
from pathlib import Path
import importlib.util

spec = importlib.util.spec_from_file_location('verify', Path(__file__).with_name('verify-benchmark-app.py'))
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
NONCE='1'*32
OLD='2'*32
HASH='a'*64
PID=1234
INPUT={
    "state_hash":HASH,"abi":"armeabi-v7a","abi_version":20,"device":{"api":30},
    "run_id":NONCE,"status":"passed","save_load_hash_equal":True,"population_initial":1000,"scenario":"synthetic_shared_region",
    "requested_days":2,"population":{"records":1000,"completed_day":2,"pending_days":0,"tiers":[80,192,0,728,0],
    "living_entities":1000,"living_humans":1000},"fictional_disease_stages":[996,4,0,0],
    "requested_record_limit":0,"record_capacity":{"lifetime_limit":100000,"initial_limit":100000,"living_limit":100000,"opted_in":False,"records":1000,"living":1000},"cargo_job_records":0,
    "execution":{"workers":1},"simulation_finished":True,"work_units":4084,"actor_steps":2000,
    "call_count":1,"save_bytes":343887,"persistence_format":"OAI21D","persistence_format_version":21,"raw_payload_kind":"dictionary_json","canonical_json_raw_bytes":None,"dictionary_wire_raw_bytes":600000,"raw_payload_bytes":600000,"compressed_payload_bytes":343831,"settlement_autonomy_requested":0,"settlement_autonomy_enabled":0,"settlement_lifecycle":{"occupied":10,"vacant":0,"abandoned":0},"lifecycle_save_load_equal":True,"inundation_record_count":0,"inundation_save_load_equal":True,"coastal_inundation":None,"medical_aid":{"total":0,"retained":0,"donors":0,"oldest_event":0,"newest_event":0},"medical_aid_save_load_equal":True,"medical_aid_event":None,"auto_barter":{"enabled":0,"proposed":0,"distinct_makers":0,"pending":0,"accepted":0,"closed_without_exchange":0,"history_limit":10000},"auto_barter_save_load_equal":True,"autonomous_barter_offer":None,"ration":{"enabled":0,"issued":[0,0,0],"consumed":[0,0,0],"oldest_event":0,"newest_event":0,"settlements":0,"retained":0},"ration_save_load_equal":True,"communal_ration_event":None,"finite_shelter":{"enabled":0,"sites":0,"total_protected_days":0},"finite_shelter_save_load_equal":True,"finite_shelter_site":None,"survey_diffusion":{"enabled":0,"sites":0,"pending":0,"adopted":0,"attempts":0,"refusals":0,"closed":0},"survey_diffusion_save_load_equal":True,"survey_diffusion_site":None,"demand_cargo":{"enabled":0,"contacts":0,"offers":0,"pending":0,"delivered":0,"closed_without_delivery":0,"credited":[0,0,0,0,0,0]},"demand_cargo_save_load_equal":True,"observed_demand_delivery":None,"work_proficiency":{"enabled":0,"profiles":0,"days":[0,0,0,0,0],"work":[0,0,0,0,0],"bonus":[0,0,0,0,0]},"work_proficiency_save_load_equal":True,"work_proficiency_comparison":None,"soil_care":{"enabled":0,"sites":0,"harvests":0,"depleted":0,"natural_recovered":0,"compost_used":0,"compost_recovered":0},"soil_save_load_equal":True,"soil_comparison":None,"peak_rss_kib":123000,"p50_ns":10,"p95_ns":10,"p99_ns":10,
    "max_ns":10,"simulation_ns":12,"total_ns":100,"total_cpu_ns":80,"save_total_ns":60,"load_ns":20
}


def report(r=None,pid=PID,time='00:00:01.001'):
    return f'12-26 {time} {pid:5} 4567 I OriginAIBench: ORIGINAI_BENCHMARK_REPORT '+json.dumps(r or INPUT)


def marker(pid=PID,nonce=NONCE,abi='armeabi-v7a',time='00:00:01.002',kind='OK'):
    return f'12-26 {time} {pid:5} 4567 I OriginAIBench: ORIGINAI_BENCHMARK_{kind} run_id={nonce} abi={abi} hash={HASH}'


def verify(lines):
    return mod.verify(lines,{"state_hash":HASH,"abi_version":20,"persistence_format":"OAI21D","persistence_format_version":21,"raw_payload_bytes":600000,"dictionary_wire_raw_bytes":600000,"compressed_payload_bytes":343831,"save_bytes":343887,"settlement_lifecycle":{"occupied":10,"vacant":0,"abandoned":0},"population_initial":1000,"requested_days":2,"scenario":"synthetic_shared_region","inundation_record_count":0,"medical_aid":{"total":0,"retained":0,"donors":0,"oldest_event":0,"newest_event":0},"auto_barter":{"enabled":0,"proposed":0,"distinct_makers":0,"pending":0,"accepted":0,"closed_without_exchange":0,"history_limit":10000},"ration":{"enabled":0,"issued":[0,0,0],"consumed":[0,0,0],"oldest_event":0,"newest_event":0,"settlements":0,"retained":0},"finite_shelter":{"enabled":0,"sites":0,"total_protected_days":0},"survey_diffusion":{"enabled":0,"sites":0,"pending":0,"adopted":0,"attempts":0,"refusals":0,"closed":0},"demand_cargo":{"enabled":0,"contacts":0,"offers":0,"pending":0,"delivered":0,"closed_without_delivery":0,"credited":[0,0,0,0,0,0]},"work_proficiency":{"enabled":0,"profiles":0,"days":[0,0,0,0,0],"work":[0,0,0,0,0],"bonus":[0,0,0,0,0]},"soil_care":{"enabled":0,"sites":0,"harvests":0,"depleted":0,"natural_recovered":0,"compost_used":0,"compost_recovered":0}},'armeabi-v7a',30,PID,NONCE)


class TestParser(unittest.TestCase):
    def test_exact_duplicates(self):
        self.assertEqual(verify([report(),marker(),report(),marker()]),INPUT)

    def test_stale_previous_run(self):
        old_report=report(dict(INPUT,run_id=OLD,abi='arm64-v8a'),pid=9999)
        old_marker=marker(pid=9999,nonce=OLD,abi='arm64-v8a')
        self.assertEqual(verify([old_report,old_marker,report(),marker(),old_report]),INPUT)

    def test_stale_only_never_passes(self):
        with self.assertRaises(ValueError):
            verify([report(dict(INPUT,run_id=OLD),pid=9999),marker(pid=9999,nonce=OLD)])

    def test_distinct_report_rejected(self):
        with self.assertRaises(ValueError):
            verify([report(),report(dict(INPUT,total_ns=101)),marker()])

    def test_same_payload_different_timestamp_rejected(self):
        with self.assertRaises(ValueError):
            verify([report(),report(time='00:00:01.003'),marker()])

    def test_other_pid_same_nonce_rejected(self):
        with self.assertRaises(ValueError):
            verify([report(),report(pid=999),marker()])

    def test_same_pid_other_nonce_rejected(self):
        with self.assertRaises(ValueError):
            verify([report(),report(dict(INPUT,run_id=OLD)),marker()])

    def test_duplicate_distinct_marker_rejected(self):
        with self.assertRaises(ValueError):
            verify([report(),marker(),marker(time='00:00:01.003')])

    def test_wrong_abi_version_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,abi_version=19)),marker()])

    def test_wrong_capacity_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,requested_record_limit=110000)),marker()])

    def test_legacy_format_rejected_for_ci(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,persistence_format="OAI20D",persistence_format_version=20)),marker()])

    def test_conflicting_dictionary_metrics_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,raw_payload_bytes=600001)),marker()])

    def test_valid_compression_variation_accepted(self):
        varied=dict(INPUT,save_bytes=343888,compressed_payload_bytes=343832)
        self.assertEqual(verify([report(varied),marker()]),varied)

    def test_unexpected_settlement_autonomy_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,settlement_autonomy_enabled=1)),marker()])

    def test_lifecycle_conflict_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,settlement_lifecycle={"occupied":9,"vacant":1,"abandoned":0})),marker()])

    def test_inundation_count_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,inundation_record_count=1)),marker()])

    def test_inundation_reload_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,inundation_save_load_equal=False)),marker()])

    def test_coastal_fixture_conservation_and_freshness(self):
        c={"site":1,"storm_day":20,"severity":3,"affected_days":1,"initial_food":70,"remaining_food":43,
           "storage_spoiled_total":27,"inundation_food_spoiled_total":10,"food_conserved":True}
        r=dict(INPUT,population_initial=1,scenario="synthetic_coastal_inundation",requested_days=20,
               population=dict(INPUT["population"],completed_day=20),inundation_record_count=1,coastal_inundation=c)
        self.assertEqual(mod.verify([report(r),marker()],r,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,coastal_inundation=dict(c,remaining_food=42))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_medical_summary_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,medical_aid_save_load_equal=False)),marker()])

    def test_medical_fixture_rejects_missing_actual_use(self):
        aid={"id":1,"day":13,"donor":70,"patient":69,"medicine_owned_before":4,"injury_before":0,"illness_before":26,"donor_total_aid":1,"medicine_used":1}
        r=dict(INPUT,population_initial=76,scenario="synthetic_medical_aid",requested_days=13,
            population=dict(INPUT["population"],completed_day=13),
            medical_aid={"total":1,"retained":1,"donors":1,"oldest_event":1,"newest_event":1},medical_aid_event=aid)
        self.assertEqual(mod.verify([report(r),marker()],r,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,medical_aid_event=dict(aid,medicine_used=0))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_barter_reload_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,auto_barter_save_load_equal=False)),marker()])

    def test_autonomous_barter_fixture_checks_conservation(self):
        trade={"offer":1,"maker":6,"receiver":7,"autonomous":True,"posted_day":1,"resolved_day":2,"accepted":True,
               "offered_asset":2,"offered_amount":1,"requested_asset":3,"requested_amount":1,
               "maker_wood":5,"maker_stone":1,"receiver_wood":1,"receiver_stone":5,"resources_conserved":True}
        r=dict(INPUT,population_initial=8,scenario="synthetic_autonomous_barter",
               auto_barter={"enabled":1,"proposed":1,"distinct_makers":1,"pending":0,"accepted":1,"closed_without_exchange":0,"history_limit":10000},
               autonomous_barter_offer=trade)
        self.assertEqual(mod.verify([report(r),marker()],r,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,autonomous_barter_offer=dict(trade,maker_wood=6))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_ration_reload_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,ration_save_load_equal=False)),marker()])

    def test_communal_ration_fixture_checks_reservation(self):
        event={"id":1,"actor":1,"settlement":1,"day":10,"kind":3,"stock_before":1,"consumed":True,"manufactured_units":2,
            "unreserved_before":1,"unreserved_after":0,"sanitation_reserved":0,"sanitation_spent":1,
            "potable_consumed_before":0,"potable_consumed_after":1,"processed_water_used_total":2,"reserve_conserved":True,
            "setup_days":9,"setup_work":153,"setup_calls":9}
        r=dict(INPUT,population_initial=4,scenario="synthetic_communal_ration",requested_days=10,
            population=dict(INPUT["population"],completed_day=10),
            ration={"enabled":1,"issued":[0,0,1],"consumed":[0,0,1],"oldest_event":1,"newest_event":1,"settlements":1,"retained":1},
            communal_ration_event=event)
        self.assertEqual(mod.verify([report(r),marker()],r,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,communal_ration_event=dict(event,sanitation_spent=0))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_shelter_reload_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,finite_shelter_save_load_equal=False)),marker()])

    def test_shelter_fixture_rejects_duplicate_claimants(self):
        site={"site":1,"built":True,"accepted_invites":8,"spawn_attempts":9,"baseline_people":4,"claims":4,
              "capacity":4,"used_today":0,"remaining":4,"total_protected_days":12,"actors":[2,4,5,7],"capacity_at_claim":[4,4,4,4],
              "unique_claims_within_capacity":True,"setup_days":4,"setup_calls":4,"setup_work":68,"observed_days":3}
        r=dict(INPUT,population_initial=13,scenario="synthetic_finite_shelter",requested_days=7,
               population=dict(INPUT["population"],completed_day=7),
               finite_shelter={"enabled":1,"sites":1,"total_protected_days":12},finite_shelter_site=site)
        self.assertEqual(mod.verify([report(r),marker()],r,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,finite_shelter_site=dict(site,actors=[2,2,5,7]))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_diffusion_reload_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,survey_diffusion_save_load_equal=False)),marker()])

    def test_diffusion_fixture_rejects_immediate_effect(self):
        site={"destination":2,"source":1,"research":1,"carrier":2,"learner":14,"source_learned_day":21,
              "migration_started":21,"arrived_day":22,"demonstrated_day":24,"traversed":1,"learned_day":25,"effective_day":26,
              "stone_before":2,"fiber_before":2,"stone_after":1,"fiber_after":1,"survey_days_before":2,"survey_days_after":1,
              "original_local_research":False,"material_conserved":True,"setup_days":21,"setup_calls":21,"setup_work":609}
        r=dict(INPUT,population_initial=21,scenario="synthetic_survey_diffusion",requested_days=25,
               population=dict(INPUT["population"],completed_day=25),
               survey_diffusion={"enabled":1,"sites":1,"pending":0,"adopted":1,"attempts":1,"refusals":3,"closed":0},survey_diffusion_site=site)
        self.assertEqual(mod.verify([report(r),marker()],r,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,survey_diffusion_site=dict(site,effective_day=25))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_demand_reload_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,demand_cargo_save_load_equal=False)),marker()])

    def test_demand_credit_conservation(self):
        d={"source":1,"destination":2,"observer":1,"peer":2,"task":1,"job":1,"observed_day":3,"posted_day":6,
           "delivered_day":7,"credited_day":7,"resource":2,"amount":4,"credited":4,"task_progress_before":0,"task_progress_after":4,
           "destination_wood_before":0,"destination_wood_after":4,"delivered":True,"matching_task_credit":True,
           "setup_days":6,"setup_calls":6,"setup_work":84}
        r=dict(INPUT,population_initial=2,scenario="synthetic_observed_demand_cargo",requested_days=7,
               population=dict(INPUT["population"],completed_day=7),
               demand_cargo={"enabled":1,"contacts":1,"offers":1,"pending":0,"delivered":1,"closed_without_delivery":0,"credited":[0,0,4,0,0,0]},observed_demand_delivery=d)
        self.assertEqual(mod.verify([report(r),marker()],r,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,observed_demand_delivery=dict(d,task_progress_after=3))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_fragmented_report_and_exact_duplicate(self):
        raw=json.dumps(INPUT,separators=(",",":")).encode()
        data=base64.b64encode(raw).decode();digest=hashlib.sha256(raw).hexdigest()
        parts=[data[i:i+1800] for i in range(0,len(data),1800)]
        lines=[f"12-26 00:00:01.001 {PID:5} 4567 I OriginAIBench: ORIGINAI_BENCHMARK_REPORT_PART run_id={NONCE} index={i+1}/{len(parts)} sha256={digest} data={part}" for i,part in enumerate(parts)]
        self.assertEqual(verify(lines+lines+[marker()]),INPUT)
        with self.assertRaises(ValueError): verify(lines[:-1]+[marker()])
        with self.assertRaises(ValueError): verify(lines[::-1]+[marker()])
        with self.assertRaises(ValueError): verify(lines+[lines[0].replace("01.001","01.002"),marker()])
        corrupted=lines.copy();corrupted[0]=corrupted[0].replace("data=e","data=A",1)
        if corrupted!=lines:
            with self.assertRaises(ValueError): verify(corrupted+[marker()])

    def test_proficiency_reload_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,work_proficiency_save_load_equal=False)),marker()])

    def test_proficiency_comparison_cost_and_independent_timing(self):
        p={"prior_real_jobs":3,"craft_days_before":6,"craft_work_before":6,"craft_days_after":7,"craft_work_after":8,"last_units":2,
           "experienced_completed_day":8,"generic_completed_day":9,"tool_uses_before":24,"tool_uses_after":23,"generic_tool_uses_after":23,
           "wood_processed_delta":2,"split_timber_created":1,"same_inputs_cost_and_outputs":True,"setup_days":7,"setup_calls":7,"setup_work":77,
           "generic_control_calls":2,"generic_control_work":22,"generic_control_ns":1000}
        r=dict(INPUT,population_initial=1,scenario="synthetic_work_proficiency",requested_days=8,
               population=dict(INPUT["population"],completed_day=8),
               work_proficiency={"enabled":1,"profiles":1,"days":[7,0,0,0,0],"work":[8,0,0,0,0],"bonus":[1,0,0,0,0]},work_proficiency_comparison=p)
        expected=dict(r,work_proficiency_comparison=dict(p,generic_control_ns=2000))
        self.assertEqual(mod.verify([report(r),marker()],expected,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,work_proficiency_comparison=dict(p,generic_tool_uses_after=24))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_soil_reload_rejected(self):
        with self.assertRaises(ValueError): verify([report(dict(INPUT,soil_save_load_equal=False)),marker()])

    def test_soil_control_and_compost_conservation(self):
        sc={"first_yield":14,"control_first_yield":14,"second_yield":13,"control_second_yield":14,
            "second_fertility":79,"control_second_fertility":85,"second_health":97,"control_second_health":97,
            "second_planted":30,"control_second_planted":30,"second_harvest_day":52,"control_second_harvest_day":52,
            "before_amendment":73,"after_amendment":79,"base_fertility":85,"amendments_before":0,"amendments_after":1,"amender":2,
            "amend_gain":6,"compost_produced":2,"waste_used_before":0,"waste_used_after":2,"compost_used_before":0,"compost_used_after":1,
            "material_conserved":True,"setup_work":973,"control_work":910,"control_ns":1000}
        r=dict(INPUT,population_initial=4,scenario="synthetic_soil_care",requested_days=56,
               population=dict(INPUT["population"],completed_day=56),
               soil_care={"enabled":1,"sites":1,"harvests":2,"depleted":12,"natural_recovered":0,"compost_used":1,"compost_recovered":6},soil_comparison=sc)
        expected=dict(r,soil_comparison=dict(sc,control_ns=2000))
        self.assertEqual(mod.verify([report(r),marker()],expected,"armeabi-v7a",30,PID,NONCE),r)
        bad=dict(r,soil_comparison=dict(sc,compost_used_after=0))
        with self.assertRaises(ValueError): mod.verify([report(bad),marker()],bad,"armeabi-v7a",30,PID,NONCE)

    def test_fail_rejected(self):
        with self.assertRaises(ValueError): verify([report(),marker(kind='FAIL')])

    def test_inconsistent_marker_rejected(self):
        with self.assertRaises(ValueError): verify([report(),marker(abi='arm64-v8a')])


if __name__=='__main__':unittest.main()
