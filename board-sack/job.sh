#!/bin/bash
# job.sh <lambda 0.3|0.5> <seed>   (0.3 leaves OFM_LAMBDA unset: the code's own value)
W=$(dirname "$(readlink -f "$0")")
log=$W/logs/user_$1_$2.log
grep -q '^EXIT 0$' "$log" 2>/dev/null && exit 0
cd $W/wt/src-tauri/crates/season-harness
extra=(); [ "$1" != 0.3 ] && extra=(OFM_LAMBDA=$1)
start=$(date +%s)
env OFM_DELEGATE=1 OFM_TRACE_USER=1 SACK_SEEDS=$2-$2 "${extra[@]}" $W/bin/m --exact measure_user --ignored --nocapture > $log 2>&1
rc=$?
echo "EXIT $rc" >> $log
echo "$(date +%T) user $1 $2 rc $rc secs $(( $(date +%s) - start ))" >> $W/queue.log
