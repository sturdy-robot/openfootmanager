#!/bin/bash
# job.sh build money cap lambda seed   (build: plain = unedited code, unset = edited with no switches, edit)
W=$(dirname "$(readlink -f "$0")")
log=$W/logs/$1_$2_$3_$4_$5.log
grep -q '^EXIT 0$' "$log" 2>/dev/null && exit 0
cd $W/chk/src-tauri/crates/season-harness
start=$(date +%s)
case $1 in
 plain) env SACK_SEEDS=$5-$5 $W/bin/plain --exact measure_computer --ignored --nocapture > $log 2>&1;;
 unset) env SACK_SEEDS=$5-$5 $W/bin/edit --exact measure_computer --ignored --nocapture > $log 2>&1;;
 edit) env SACK_SEEDS=$5-$5 OFM_MONEY=$2 OFM_CAP=$3 OFM_LAMBDA=$4 OFM_TRACE_MONEY=all $W/bin/edit --exact measure_computer --ignored --nocapture > $log 2>&1;;
esac
rc=$?
echo "EXIT $rc" >> $log
echo "$(date +%T) $1 $2 $3 $4 $5 rc $rc secs $(( $(date +%s) - start ))" >> $W/queue.log
