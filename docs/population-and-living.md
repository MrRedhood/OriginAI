# Population and local life

These are independent development modes in OriginAI. OriginFall integration and rendering remain separate. Never add a synthetic census to a spatial census representing the same people.

## Aggregate population

Use the offline example from the repository root. Choose a fresh directory. Each write produces a new checkpoint and preserves earlier ones.

```sh
cargo build --release --locked --example population
app=target/release/examples/population
"$app" demo new start 51 10000000000000 1
"$app" demo edit start named 9999999999999 Tara Builder Arrival
"$app" demo migrate named moved 8000000000001 10000000000000 2
"$app" demo supply moved fed 2 730000000000000 730000000000000
"$app" demo advance fed year 365
"$app" demo births year next 2 50
"$app" demo deaths next final 25 49
"$app" demo census final
"$app" demo profile final 9999999999999
```

The expected counts are 10,000,000,000,025 living and 25 deceased. Region 1 has unmet demand for 2,920,000,000,000,000 units each of food and water. The aggregate API returns these deficits to the caller. It does not simulate individual survival, assign causes of death, automatically reproduce or make social decisions. Births and deaths are explicit inputs. Region IDs are supplied by the host.

IDs start at one and never recycle. Seed and identity determine default age and personality. The synthetic starting age is under 80 years, and recorded births start at age zero. Age freezes on death. The generated labels are placeholders for host names. Identity persists across moves. Queries use a binary search on contiguous ID runs. Splitting or merging ranges and advancing resource demand scale with fragmentation, independent of how many people an unchanged range represents.

The numerical limit is 100 trillion issued IDs, including the deceased. There are at most 65,536 contiguous runs and 65,536 stocked regions per world. Random single-person life events can exhaust this capacity well before the ID limit. Rejected changes leave the previous ranges intact. The spatial engine still supports at most 100,000 living entities. No full-detail promotion or reconciliation between modes is implemented.

The in-memory Population has 2,048 custom records. The CLI uses Archive, which writes immutable indexed blocks for individual edits instead. Use Archive::profile for the final edited record. Each record holds a name, occupation and up to eight short memories. Archive::world exposes only the compact base. Keep the entire profiles directory and all needed .opa checkpoints together. Old blocks may still back older saves. Storage grows with edits. There is no automatic cleanup or disk quota manager. Restore validates the checkpoint and root, then validates descendant blocks on demand. There is no claim of full-disk crash recovery, malicious file protection or physical Android throughput.

## Spatial citizens

WorldV3::set_purpose_continuity(actor, true) enables the behavior for a living adult human in spatial version 20 at a completed day boundary. Earlier snapshots default to disabled. A purpose can survive 30-day reviews when completed work increases. It stops renewing after a year. Failures, pauses and emergencies do not count as work. Urgent needs can interrupt a plan. Reviews discount the previous goal and consider opportunities and seeded variation. Only the existing supplies, study, social, exploration and contribution purposes participate. This does not create unlimited free-form plans.

Optional camp provisioning accounts for the next weekly site review. The 24 paired synthetic worlds used 100 and 1,000 initial people with seeds 1 through 11 and 12345. At day 365 the baseline 919c522 had 1,591 living people and 84 occupied sites out of 240. The revised policy had 1,578 living and 126 occupied out of 344. Births count toward the population. The tradeoff needs further tuning. All revised annual runs matched after compact save and reload partway through a day.

## Local encounters

The Rust world_v3::living API consumes FAU numbers from the OriginFall fauna supplement 003 and PLT numbers from the 271-primary flora status register. Resolve shared art aliases before calling it. Animal and plant instance IDs are distinct from asset numbers. These are simulation roles and provisional game responses. They have not undergone individual species or field validation.

A Habitat holds at most 64 animals and 128 plants within mutual perception. Keep habitats small because local target search is quadratic. The host owns habitat membership, geospatial movement, stock transfers, timing, species compatibility and rendering. Supply Conditions with predator/prey and animal/plant links, flowering instance IDs, freshwater drinkers and events for the current interval. Empty links intentionally imply no feeding pairs. Only supply care feed or specialist stock appropriate for the local consumers. Do not replicate the same stock across habitats. Use take_animal to transfer an individual, preserving its state. Reactions are action requests and local outcomes. Fleeing does not teleport an animal or automatically remove it from the habitat.

The local model includes hunger, thirst, fatigue, brief activity persistence, individual temperament, fear decay, trust, competition for water, feeding, pursuit, injury, carrion and pollen carried between distinct flowering individuals. Cut plants cannot be harvested twice. Environmental inputs include moisture, light, wind and temperature suitability. Stormbark and Glowfern have invented wind and night responses. Habitat state can be serialized with Serde. Supply the same conditions and climate on replay. Standalone habitat snapshots are for trusted host state. They are not embedded in the spatial save format.

The engine does not yet link these reactions to Godot assets, autonomous citizen interaction commands, animation playback, full food webs, animal breeding, pathfinding between habitats or physics for every inanimate object. No existing game saves are migrated automatically.
