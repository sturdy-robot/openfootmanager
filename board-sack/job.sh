#!/bin/bash
# job.sh kind variant lambda seed   (kind: computer = edited build, plain = unedited build)
W=$(dirname "$(readlink -f "$0")")
log=$W/logs/$1_$2_$3_$4.log
grep -q '^EXIT 0$' "$log" 2>/dev/null && exit 0
cd $W/chk
bin=edit; [ $1 = plain ] && bin=plain
start=$(date +%s)
env SACK_SEEDS=$4-$4 OFM_MONEY=$2 OFM_LAMBDA=$3 OFM_TRACE_MONEY=all $W/bin/$bin --exact measure_computer --ignored --nocapture > $log 2>&1
rc=$?
echo "EXIT $rc" >> $log
echo "$(date +%T) $1 $2 $3 $4 rc $rc secs $(( $(date +%s) - start ))" >> $W/queue.log
