#!/usr/bin/env bash
set -euo pipefail
mkdir -p reports
cargo fmt --all -- --check
# Validate source compatibility for every independently includable public C ABI.
for h in include/*.h; do
    printf '#include "%s"\nint main() { return 0; }\n' "$(basename "$h")" |
        c++ -std=c++20 -Wall -Wextra -Werror -fsyntax-only -x c++ -Iinclude -
done
cargo clippy --locked --all-targets -- -D warnings
cmake -S . -B build/native -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=ON
cmake --build build/native
ctest --test-dir build/native --output-on-failure
cargo test --locked -- --format pretty | tee reports/rust-tests.log
cargo build --release --locked
nm -D --defined-only target/release/liboriginai.so | awk '{print $NF}' | LC_ALL=C sort | diff -u tests/exports.txt -
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/consumer.c -Ltarget/release -loriginai -o build/consumer
LD_LIBRARY_PATH="$PWD/target/release" build/consumer
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session.c -Ltarget/release -loriginai -o build/session
LD_LIBRARY_PATH="$PWD/target/release" build/session
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v3.c -Ltarget/release -loriginai -o build/session_v3
LD_LIBRARY_PATH="$PWD/target/release" build/session_v3
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v4.c -Ltarget/release -loriginai -o build/session_v4
LD_LIBRARY_PATH="$PWD/target/release" build/session_v4
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v5.c -Ltarget/release -loriginai -o build/session_v5
LD_LIBRARY_PATH="$PWD/target/release" build/session_v5
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v6.c -Ltarget/release -loriginai -o build/session_v6
LD_LIBRARY_PATH="$PWD/target/release" build/session_v6
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v7.c -Ltarget/release -loriginai -o build/session_v7
LD_LIBRARY_PATH="$PWD/target/release" build/session_v7
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v8.c -Ltarget/release -loriginai -o build/session_v8
LD_LIBRARY_PATH="$PWD/target/release" build/session_v8
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v9.c -Ltarget/release -loriginai -o build/session_v9
LD_LIBRARY_PATH="$PWD/target/release" build/session_v9
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v10.c -Ltarget/release -loriginai -o build/session_v10
LD_LIBRARY_PATH="$PWD/target/release" build/session_v10
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/dictionary_v11.c -Ltarget/release -loriginai -o build/dictionary_v11
LD_LIBRARY_PATH="$PWD/target/release" build/dictionary_v11
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v11.c -Ltarget/release -loriginai -o build/session_v11
LD_LIBRARY_PATH="$PWD/target/release" build/session_v11
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v12.c -Ltarget/release -loriginai -o build/session_v12
LD_LIBRARY_PATH="$PWD/target/release" build/session_v12
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v13.c -Ltarget/release -loriginai -o build/session_v13
LD_LIBRARY_PATH="$PWD/target/release" build/session_v13
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v14.c -Ltarget/release -loriginai -o build/session_v14
LD_LIBRARY_PATH="$PWD/target/release" build/session_v14
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v15.c -Ltarget/release -loriginai -o build/session_v15
LD_LIBRARY_PATH="$PWD/target/release" build/session_v15
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v16.c -Ltarget/release -loriginai -o build/session_v16
LD_LIBRARY_PATH="$PWD/target/release" build/session_v16
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v17.c -Ltarget/release -loriginai -o build/session_v17
LD_LIBRARY_PATH="$PWD/target/release" build/session_v17
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v18.c -Ltarget/release -loriginai -o build/session_v18
LD_LIBRARY_PATH="$PWD/target/release" build/session_v18
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v19.c -Ltarget/release -loriginai -o build/session_v19
LD_LIBRARY_PATH="$PWD/target/release" build/session_v19
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/session_v20.c -Ltarget/release -loriginai -o build/session_v20
LD_LIBRARY_PATH="$PWD/target/release" build/session_v20
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/c_local_terrain_v1.c -Ltarget/release -loriginai -o build/c_local_terrain_v1
LD_LIBRARY_PATH="$PWD/target/release" build/c_local_terrain_v1 tests/fixtures/local_terrain_actual_v1.json tests/fixtures/local_terrain_actual_ocean_v1.json tests/fixtures/local_terrain_actual_shoreline_v1.json
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/c_planned_route_v1.c -Ltarget/release -loriginai -o build/c_planned_route_v1
LD_LIBRARY_PATH="$PWD/target/release" build/c_planned_route_v1
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/c_local_expansion_v2.c -Ltarget/release -loriginai -o build/c_local_expansion_v2
LD_LIBRARY_PATH="$PWD/target/release" build/c_local_expansion_v2 tests/fixtures/local_terrain_actual_v1.json tests/fixtures/local_terrain_actual_expanded_v2.json
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/c_completed_weather_v1.c -Ltarget/release -loriginai -o build/c_completed_weather_v1
LD_LIBRARY_PATH="$PWD/target/release" build/c_completed_weather_v1 tests/fixtures/local_terrain_actual_v1.json tests/fixtures/local_terrain_actual_expanded_v2.json
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/c_committed_movement_v1.c -Ltarget/release -loriginai -o build/c_committed_movement_v1
LD_LIBRARY_PATH="$PWD/target/release" build/c_committed_movement_v1
cc -std=c11 -Wall -Wextra -Werror -Iinclude tools/integration/citizen_snapshot_fixture.c -Ltarget/release -loriginai -o build/citizen_snapshot_fixture
LD_LIBRARY_PATH="$PWD/target/release" build/citizen_snapshot_fixture > reports/citizen-view.json
python3 -c 'import json; d=json.load(open("reports/citizen-view.json")); assert d["schema"]==1 and [len(s["rows"]) for s in d["scenes"]]==[5,32]'
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/transactions_v20.c -Ltarget/release -loriginai -o build/transactions_v20
LD_LIBRARY_PATH="$PWD/target/release" build/transactions_v20 | tee reports/transactions_v20.json
python3 tools/test-benchmark-app-parser.py
python3 tools/test-native-probe-log.py
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/benchmark_v4.c -Ltarget/release -loriginai -o build/benchmark_v4
LD_LIBRARY_PATH="$PWD/target/release" build/benchmark_v4 1000 10 4096 1 | tee reports/v4-native-benchmark.json
python3 tools/scenarios.py
cargo build --locked --release --example cohorts
python3 tools/behavior.py

cargo build --release --locked --example shared_world
python3 tools/shared_world_bench.py
cargo build --release --locked --example hierarchical_world
python3 tools/hierarchical_bench.py --smoke
cargo build --release --locked --example family_world
python3 tools/family_bench.py
cargo build --release --locked --example economy_world
python3 tools/economy_bench.py
cargo build --release --locked --example governance_world
python3 tools/governance_bench.py
cargo build --release --locked --example science_world
python3 tools/science_bench.py
cargo build --release --locked --example resilience_world
python3 tools/resilience_bench.py
cc -std=c11 -O2 -Wall -Wextra -Werror -Iinclude tests/android_bench/host_test.c -Ltarget/release -loriginai -o build/benchmark_app_host_test
LD_LIBRARY_PATH="$PWD/target/release" build/benchmark_app_host_test
cc -std=c11 -O2 -Wall -Wextra -Werror -Iinclude tests/android_bench/benchmark.c -Ltarget/release -loriginai -o build/benchmark_app_host
LD_LIBRARY_PATH="$PWD/target/release" build/benchmark_app_host 1000 2 4096 > reports/benchmark-app-host.json
python3 -m json.tool reports/benchmark-app-host.json >/dev/null

cargo build --release --locked --example cargo_world
python3 tools/cargo_bench.py

cargo build --release --locked --example resilience_dictionary_v11
target/release/examples/resilience_dictionary_v11 1000 30 12345 > reports/v11-dictionary-smoke.json
python3 -c 'import json; d=json.load(open("reports/v11-dictionary-smoke.json")); assert d["save_load_hash_equal"] and d["completed_day"]==30 and d["dictionary_wire_raw_bytes"]<d["serialized_footprint"]["base"]["full_snapshot_json_bytes"]'
cargo build --release --locked --example settlement_autonomy_world
python3 tools/settlement_autonomy_bench.py
cargo build --release --locked --example historical_memory_world
target/release/examples/historical_memory_world 1000 30 12345 --reserve --save > reports/v13-memory-smoke.json
python3 -c 'import json; a=json.load(open("reports/v13-memory-smoke.json")); assert a["save_load_hash_equal"] and not a["historical_spare_bytes"] and not a["allocator_account_errors"]'

cargo build --release --locked --example inundation_world
python3 tools/inundation_bench.py

python3 tools/spatial_cli_bench.py --days 10
cargo build --release --locked --example medical_aid_world
python3 tools/medical_aid_bench.py
cargo build --release --locked --example auto_barter_world
python3 tools/auto_barter_bench.py
cargo build --release --locked --example rations_world
python3 tools/rations_bench.py

cargo build --release --locked --example shelter_world_v16
python3 tools/shelter_bench.py

cargo build --release --locked --example diffusion_world
python3 tools/diffusion_bench.py

python3 tools/validate_traceability.py --rust-log reports/rust-tests.log

cargo build --release --locked --example demand_cargo_world
python3 tools/demand_cargo_bench.py

cargo build --release --locked --example proficiency_world
python3 tools/proficiency_bench.py

cargo build --release --locked --example soil_world
python3 tools/soil_bench.py
