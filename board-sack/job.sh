#!/bin/bash
# job.sh computer n lambda seed | job.sh mandates n seed   (OFM_MONEY unset = V3, the code)
W=$(dirname "$(readlink -f "$0")")
cd $W/chk/src-tauri/crates/season-harness
start=$(date +%s)
case $1 in
 computer) log=$W/logs/computer_$2_$3_$4.log
   env SACK_SEEDS=$4-$4 OFM_LAST=$2 OFM_LAMBDA=$3 $W/bin/measure_board_sack --exact measure_computer --ignored --nocapture > $log 2>&1;;
 mandates) log=$W/logs/mandates_$2_$3.log
   env MANDATE_SEEDS=$3-$3 OFM_LAST=$2 $W/bin/measure_mandates --ignored --nocapture measure_mandates > $log 2>&1;;
esac
rc=$?
echo "EXIT $rc" >> $log
echo "$(date +%T) $* rc $rc secs $(( $(date +%s) - start ))" >> $W/queue.log
