#!/bin/bash
# run.sh <cores> <tree> <test> <out> VAR=value
W=$(cd "$(dirname "$0")" && pwd); . $W/env.sh
cores=$1 tree=$2 test=$3 out=$4; shift 4
cd $W/$tree
start=$(date +%s)
env "$@" taskset -c $cores cargo test --release --manifest-path src-tauri/Cargo.toml -p season-harness --test $test -- --ignored --nocapture > $W/rows/$out.txt 2> $W/rows/$out.err
echo "exit $? secs $(( $(date +%s) - start ))" > $W/rows/$out.exit
