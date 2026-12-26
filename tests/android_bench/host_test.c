/* Exercise JNI measurement core's boundaries without relying on an emulator. */
#define main benchmark_cli_main
#include "benchmark.c"
#undef main
#include <assert.h>
typedef struct { unsigned checks; unsigned stop_at; } Stop;
static bool cancel_after(void *ctx){Stop *s=ctx;return ++s->checks>=s->stop_at;}
int main(void){
    Result a=run(1000,2,4096,12345,0,0,(Observer){0});
    Result b=run(1000,2,256,12345,0,0,(Observer){0});
    assert(!strcmp(a.status,"passed")&&!strcmp(b.status,"passed"));
    assert(a.calls<b.calls&&b.calls>1&&a.hash_verified&&b.hash_verified);
    assert(!strcmp(a.hash,b.hash)&&a.work==b.work&&a.pop.living_entities==b.pop.living_entities);
    Stop s={0,3};
    Result c=run(1000,10,256,12345,0,0,(Observer){&s,cancel_after,NULL});
    assert(!strcmp(c.status,"cancelled")&&c.calls==1&&!c.sim_complete&&!c.save_write_done);
    Result invalid=run(999,2,4096,12345,0,0,(Observer){0});
    assert(!strcmp(invalid.status,"error")&&!strcmp(invalid.stage,"parameters")&&!invalid.initialized);
    Result founder=run(5,2,256,12345,0,0,(Observer){0});
    assert(!strcmp(founder.status,"passed")&&founder.pop.living_humans==5&&founder.hash_verified);
    Result reserve=run(1000,2,4096,12345,110000,0,(Observer){0});
    assert(!strcmp(reserve.status,"passed")&&reserve.hash_verified&&reserve.capacity.opted_in&&reserve.capacity.lifetime_limit==110000);
    assert(reserve.capacity.initial_limit==100000&&reserve.capacity.living_limit==100000);
    Result denied=run(5,2,4096,12345,110000,0,(Observer){0});
    assert(!strcmp(denied.status,"error")&&!denied.initialized);
    Result autonomy=run(100,30,4096,12345,0,1,(Observer){0});
    Result autonomy_sliced=run(100,30,256,12345,0,1,(Observer){0});
    assert(!strcmp(autonomy.status,"passed")&&autonomy.hash_verified&&autonomy.lifecycle_reload_equal&&autonomy.settlement_autonomy==1);
    assert(!strcmp(autonomy_sliced.status,"passed")&&autonomy_sliced.hash_verified&&autonomy_sliced.lifecycle_reload_equal);
    assert(!strcmp(autonomy.hash,autonomy_sliced.hash)&&autonomy.settlement_autonomy==autonomy_sliced.settlement_autonomy);
    assert(autonomy.lifecycle.occupied==autonomy_sliced.lifecycle.occupied&&autonomy.lifecycle.vacant==autonomy_sliced.lifecycle.vacant&&autonomy.lifecycle.abandoned==autonomy_sliced.lifecycle.abandoned);
    Result wrong_autonomy=run(1000,2,4096,12345,0,2,(Observer){0});
    assert(!strcmp(wrong_autonomy.status,"error")&&!wrong_autonomy.initialized);
    assert(a.version==20&&b.version==20&&founder.version==20&&a.capacity.lifetime_limit==100000&&!a.capacity.opted_in);
    assert(a.persistence_format==21&&a.payload_metrics&&a.compressed_payload_bytes+56==a.save_bytes&&a.lifecycle_reload_equal&&a.settlement_autonomy==0);
    printf("OAI21D %u-byte container, raw %" PRIu64 "; lifecycle %u occupied/%u vacant/%u abandoned; enabled run %u/%u/%u.\n",
        a.save_bytes,a.raw_payload_bytes,a.lifecycle.occupied,a.lifecycle.vacant,a.lifecycle.abandoned,
        autonomy.lifecycle.occupied,autonomy.lifecycle.vacant,autonomy.lifecycle.abandoned);
    Result coast=run(1,1,4096,12345,0,0,(Observer){0});
    Result coast_sliced=run(1,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(coast.status,"passed")&&coast.hash_verified&&coast.have_coast_record&&coast.inundation_reload_equal&&coast.inundation_count==1);
    assert(!strcmp(coast_sliced.status,"passed")&&coast_sliced.hash_verified&&coast_sliced.inundation_reload_equal);
    assert(!strcmp(coast.hash,coast_sliced.hash)&&same_inundation(&coast.coast_record,&coast_sliced.coast_record));
    assert(coast.coast_record.food_spoiled_total>0&&coast.coast_food_remaining+coast.coast_total_spoiled==70);
    printf("Coastal inundation day %u, severity %u, food %" PRIu64 " lost by inundation, stock %u + total spoilage %" PRIu64 " = 70, hash %s.\n",
        coast.coast_day,coast.coast_severity,coast.coast_record.food_spoiled_total,coast.coast_food_remaining,coast.coast_total_spoiled,coast.hash);
    Result aid=run(64,1,4096,12345,0,0,(Observer){0});
    Result aid_sliced=run(64,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(aid.status,"passed")&&aid.hash_verified&&aid.have_aid_event&&aid.medical_reload_equal&&aid.medical.total>0);
    assert(!strcmp(aid_sliced.status,"passed")&&aid_sliced.hash_verified&&aid_sliced.medical_reload_equal);
    assert(!strcmp(aid.hash,aid_sliced.hash)&&same_aid_summary(&aid.medical,&aid_sliced.medical)&&same_aid_event(&aid.aid_event,&aid_sliced.aid_event));
    assert(aid.population==76&&aid.aid_event.donor!=aid.aid_event.patient&&aid.aid_patient.medicine_used>0&&aid.aid_donor.donated>0);
    assert(a.have_medical&&a.medical_reload_equal&&a.medical.total==0);
    printf("Medical aid day %u, donor %" PRIu64 ", patient %" PRIu64 ", medicine used %u, total aid %" PRIu64 ", hash %s.\n",
        aid.aid_event.day,aid.aid_event.donor,aid.aid_event.patient,aid.aid_patient.medicine_used,aid.medical.total,aid.hash);
    Result trade=run(8,1,4096,12345,0,0,(Observer){0});
    Result trade_small_budget=run(8,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(trade.status,"passed")&&trade.hash_verified&&trade.have_barter_offer&&trade.barter_reload_equal&&trade.auto_barter.accepted==1);
    assert(!strcmp(trade_small_budget.status,"passed")&&trade_small_budget.hash_verified&&trade_small_budget.barter_reload_equal);
    assert(!strcmp(trade.hash,trade_small_budget.hash)&&same_barter_summary(&trade.auto_barter,&trade_small_budget.auto_barter)&&same_barter_offer(&trade.barter_offer,&trade_small_budget.barter_offer));
    assert(trade.maker_wood+trade.receiver_wood==6&&trade.maker_stone+trade.receiver_stone==6&&trade.barter_provenance.autonomous);
    assert(a.have_auto_barter&&a.barter_reload_equal&&!a.auto_barter.enabled&&!a.auto_barter.proposed);
    printf("Autonomous barter: proposal day %u, accepted day %u, maker wood/stone %u/%u, receiver %u/%u, hash %s.\n",
        trade.barter_offer.posted_day,trade.barter_offer.resolved_day,trade.maker_wood,trade.maker_stone,trade.receiver_wood,trade.receiver_stone,trade.hash);
    Result ration=run(4,1,4096,12345,0,0,(Observer){0});
    Result ration_sliced=run(4,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(ration.status,"passed")&&ration.hash_verified&&ration.have_ration_event&&ration.ration_reload_equal);
    assert(!strcmp(ration_sliced.status,"passed")&&ration_sliced.hash_verified&&ration_sliced.ration_reload_equal);
    assert(!strcmp(ration.hash,ration_sliced.hash)&&same_ration_summary(&ration.ration,&ration_sliced.ration)&&same_ration_event(&ration.ration_event,&ration_sliced.ration_event));
    assert(ration.ration.enabled&&ration.ration.issued[2]==1&&ration.ration.consumed[2]==1&&ration.ration_remaining==0&&ration.ration_service.spent_total+ration.ration_service.reserved==1);
    assert(ration.ration_used==ration.ration_potable_after+ration.ration_service.spent_total);
    assert(a.have_ration&&a.ration_reload_equal&&!a.ration.enabled&&!a.ration.retained);
    printf("Communal ration day %u, actor %" PRIu64 ", stock %u to %u, sanitation reserved/spent %u/%" PRIu64 ", hash %s.\n",
        ration.ration_event.day,ration.ration_event.actor,ration.ration_unreserved_before,ration.ration_remaining,
        ration.ration_service.reserved,ration.ration_service.spent_total,ration.hash);
    Result shelter=run(12,1,4096,12345,0,0,(Observer){0});
    Result shelter_small_budget=run(12,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(shelter.status,"passed")&&shelter.hash_verified&&shelter.have_shelter_record&&shelter.shelter_reload_equal);
    assert(!strcmp(shelter_small_budget.status,"passed")&&shelter_small_budget.hash_verified&&shelter_small_budget.shelter_reload_equal);
    assert(!strcmp(shelter.hash,shelter_small_budget.hash)&&same_shelter_summary(&shelter.shelter,&shelter_small_budget.shelter)&&same_shelter_record(&shelter.shelter_record,&shelter_small_budget.shelter_record));
    assert(shelter.shelter_built&&shelter.shelter_joined==8&&shelter.shelter.enabled&&shelter.shelter.total_protected_days==12&&shelter.shelter_record.claims==4);
    assert(a.have_shelter&&a.shelter_reload_equal&&!a.shelter.enabled&&!a.shelter.total_protected_days);
    printf("Finite shelter built in %u days, admitted %u, claims %u, protected days %" PRIu64 ", hash %s.\n",
        shelter.setup_days,shelter.shelter_joined,shelter.shelter_record.claims,shelter.shelter.total_protected_days,shelter.hash);
    Result diffusion=run(21,1,4096,12345,0,0,(Observer){0});
    Result diffusion_small_budget=run(21,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(diffusion.status,"passed")&&diffusion.hash_verified&&diffusion.have_diffusion_record&&diffusion.diffusion_reload_equal);
    assert(!strcmp(diffusion_small_budget.status,"passed")&&diffusion_small_budget.hash_verified&&diffusion_small_budget.diffusion_reload_equal);
    assert(!strcmp(diffusion.hash,diffusion_small_budget.hash)&&same_diffusion_summary(&diffusion.diffusion,&diffusion_small_budget.diffusion)&&same_diffusion_site(&diffusion.diffusion_record,&diffusion_small_budget.diffusion_record));
    assert(diffusion.diffusion.enabled&&diffusion.diffusion.adopted==1&&diffusion.diffusion_stone_after==1&&diffusion.diffusion_fiber_after==1&&diffusion.diffusion_days_before==2&&diffusion.diffusion_days_after==1);
    assert(a.have_diffusion&&a.diffusion_reload_equal&&!a.diffusion.enabled&&!a.diffusion.adopted);
    printf("Survey diffusion research %" PRIu64 ", carrier %" PRIu64 ", learner %" PRIu64 ", adopted day %u, effective day %u, hash %s.\n",
        diffusion.diffusion_research,diffusion.diffusion_record.carrier,diffusion.diffusion_record.learner,
        diffusion.diffusion_record.learned_day,diffusion.diffusion_record.effective_day,diffusion.hash);
    Result demand=run(2,1,4096,12345,0,0,(Observer){0});
    Result demand_small_budget=run(2,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(demand.status,"passed")&&demand.hash_verified&&demand.have_demand_delivery&&demand.demand_reload_equal);
    assert(!strcmp(demand_small_budget.status,"passed")&&demand_small_budget.hash_verified&&demand_small_budget.demand_reload_equal);
    assert(!strcmp(demand.hash,demand_small_budget.hash)&&same_demand_summary(&demand.demand_cargo,&demand_small_budget.demand_cargo)&&same_demand_link(&demand.demand_link,&demand_small_budget.demand_link));
    assert(demand.demand_cargo.enabled&&demand.demand_cargo.delivered==1&&demand.demand_link.credited==4&&
           demand.demand_wood_after==demand.demand_wood_before+4&&demand.demand_task_after.progress==demand.demand_task_before.progress+4);
    assert(a.have_demand_cargo&&a.demand_reload_equal&&!a.demand_cargo.enabled&&!a.demand_cargo.offers);
    printf("Observed demand day %u, outbound day %u, delivery day %u, credited %u, hash %s.\n",
        demand.demand_link.demand.observed_day,demand.demand_delivery.posted_day,demand.demand_delivery.ended_day,demand.demand_link.credited,demand.hash);
    Result proficiency=run(3,1,4096,12345,0,0,(Observer){0});
    Result proficiency_small_budget=run(3,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(proficiency.status,"passed")&&proficiency.hash_verified&&proficiency.have_proficiency_result&&proficiency.proficiency_reload_equal);
    assert(!strcmp(proficiency_small_budget.status,"passed")&&proficiency_small_budget.hash_verified&&proficiency_small_budget.proficiency_reload_equal);
    assert(!strcmp(proficiency.hash,proficiency_small_budget.hash)&&same_proficiency_summary(&proficiency.proficiency,&proficiency_small_budget.proficiency)&&same_work_profile(&proficiency.proficiency_after,&proficiency_small_budget.proficiency_after));
    assert(proficiency.proficiency_jobs==3&&proficiency.proficiency.bonus[0]==1&&proficiency.days==8&&proficiency.control_completed_day==9);
    assert(proficiency.proficiency_goods_after.tool_uses+1==proficiency.proficiency_goods_before.tool_uses&&proficiency.proficiency_goods_after.tool_uses==proficiency.proficiency_control_goods.tool_uses);
    assert(a.have_proficiency&&a.proficiency_reload_equal&&!a.proficiency.enabled&&!a.proficiency.profiles);
    printf("Work proficiency: 3 actual prior jobs, bonus %" PRIu64 ", experienced day %u vs control day %u, exact hash %s.\n",
        proficiency.proficiency.bonus[0],proficiency.days,proficiency.control_completed_day,proficiency.hash);
    Result soil=run(6,1,4096,12345,0,0,(Observer){0});
    Result soil_small_budget=run(6,1,256,12345,0,0,(Observer){0});
    assert(!strcmp(soil.status,"passed")&&soil.hash_verified&&soil.have_soil_result&&soil.soil_reload_equal);
    assert(!strcmp(soil_small_budget.status,"passed")&&soil_small_budget.hash_verified&&soil_small_budget.soil_reload_equal);
    assert(!strcmp(soil.hash,soil_small_budget.hash)&&same_soil_summary(&soil.soil_summary,&soil_small_budget.soil_summary)&&same_soil_site(&soil.soil_site,&soil_small_budget.soil_site));
    assert(soil.soil_first.yield==soil.soil_control_first.yield&&soil.soil_second.yield<soil.soil_control_second.yield&&soil.soil_site.amendments>soil.soil_prior_amendments&&soil.soil_compost_used_after==soil.soil_compost_used_before+1);
    assert(a.have_soil&&a.soil_reload_equal&&!a.soil_summary.enabled&&!a.soil_summary.harvests);
    printf("Soil: first yield %u, repeated yield %u vs control %u, amended %u to %u, exact hash %s.\n",
        soil.soil_first.yield,soil.soil_second.yield,soil.soil_control_second.yield,soil.soil_prior_fertility,soil.soil_site.current,soil.hash);
    printf("ABI20 harness host boundaries passed; deterministic hash %s (calls %" PRIu64 " vs %" PRIu64 "); cancellation after %" PRIu64 " call.\n",a.hash,a.calls,b.calls,c.calls);
    return 0;
}
