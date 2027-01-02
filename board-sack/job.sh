#!/bin/bash
# job.sh kind seed [trace]   (kind: computer | mandates | notrace)
W=$(dirname "$(readlink -f "$0")")
case $1 in computer) log=$W/logs/computer_V9_0.3_$2.log;; *) log=$W/logs/$1_$2.log;; esac
grep -q '^EXIT 0$' "$log" 2>/dev/null && exit 0
cd $W/chk/src-tauri/crates/season-harness
start=$(date +%s)
case $1 in
 computer) env SACK_SEEDS=$2-$2 OFM_TRACE_MONEY=all $W/bin/measure_board_sack --exact measure_computer --ignored --nocapture > $log 2>&1;;
 notrace) env SACK_SEEDS=$2-$2 $W/bin/measure_board_sack --exact measure_computer --ignored --nocapture > $log 2>&1;;
 mandates) env MANDATE_SEEDS=$2-$2 $W/bin/measure_mandates --ignored --nocapture measure_mandates > $log 2>&1;;
esac
rc=$?
echo "EXIT $rc" >> $log
echo "$(date +%T) $1 $2 rc $rc secs $(( $(date +%s) - start ))" >> $W/queue.log
