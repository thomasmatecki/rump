# Recipes for running and profiling the server. `just` lists them.
# Profiling needs the devcontainer's Tempo and Pyroscope: see
# rump.wiki/PROFILING.md.
# Where the spans and profiles go. compose.yaml sets these in the `dev`
# service, but a shell can lack them.

tags := 'commit=$(git describe --always --dirty),run=$(date -u +%Y%m%dT%H%M%SZ)'
export OTEL_EXPORTER_OTLP_ENDPOINT := env("OTEL_EXPORTER_OTLP_ENDPOINT", "http://tempo:4318")
export PYROSCOPE_SERVER_ADDRESS := env("PYROSCOPE_SERVER_ADDRESS", "http://pyroscope:4040")

# What a change to restarts the server: not target/, rump.wiki/ or test-data/.

watched := "-w src -w Cargo.toml -w build.rs -w schema"

# Tags a run's spans and profiles. In a cargo-watch `-s` command, so the
# shell expands it at each restart.

[private]
default:
    @just --list

[doc("Runs the server, restarting it when a source changes")]
watch *args:
    OTEL_SERVICE_NAME=rump-server cargo watch {{ watched }} -s \
        'OTEL_RESOURCE_ATTRIBUTES="{{ tags }}" cargo run \
        --release \
        --bin rump-server -- {{ args }}'

# Each restart reports to Tempo and Pyroscope as `rump-dev`, tagged with

[doc("As `watch`, with the `profiling` feature and cargo profile")]
watch-profiled *args:
    OTEL_SERVICE_NAME=rump-server cargo watch {{ watched }} -s \
        'OTEL_RESOURCE_ATTRIBUTES="{{ tags }}" cargo run \
        --profile profiling \
        --features profiling \
        --bin rump-server -- {{ args }}'

[doc("Writes a load of INSERTs then MATCHes to target/")]
load inserts="20000" matches="200000":
    python3 scripts/gen-load.py {{ inserts }} {{ matches }} > target/load-{{ inserts }}-{{ matches }}.rump

# On port 5312, so it doesn't meet a `watch` server. Reports as

[doc("Runs a load through a profiled server")]
profile inserts="20000" matches="200000": (load inserts matches)
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build --profile profiling --features profiling --bin rump-server --bin rump-client
    addr=127.0.0.1:5312
    run=$(date -u +%Y%m%dT%H%M%SZ)
    bench="mixed-$(( {{ inserts }} / 1000 ))k-$(( {{ matches }} / 1000 ))k"
    OTEL_SERVICE_NAME=rump-bench \
    OTEL_RESOURCE_ATTRIBUTES="bench=$bench,commit=$(git describe --always --dirty),run=$run" \
        ./target/profiling/rump-server --addr "$addr" --log-level warn --span-level debug 2> "target/server-$run.log" &
    server=$!
    trap 'kill $server 2> /dev/null' EXIT
    sleep 1
    time ./target/profiling/rump-client --addr "$addr" \
        < target/load-{{ inserts }}-{{ matches }}.rump > /dev/null
    # The server has no signal handler, so killing it doesn't flush: wait
    # out Pyroscope's 10 s push and the span exporter's 5 s batch.
    echo "Waiting 15 s for the last profiles and spans…"
    sleep 15
    echo "Pyroscope: {service_name=\"rump-bench\", run=\"$run\"}"
    echo "Tempo:     {resource.service.name=\"rump-bench\" && resource.run=\"$run\"}"
