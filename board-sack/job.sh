#!/bin/bash
# job.sh kind variant lambda seed
W=$(dirname "$(readlink -f "$0")")
log=$W/logs/$1_$2_$3_$4.log
grep -q '^EXIT 0$' "$log" 2>/dev/null && exit 0
cd $W/chk
if [ $1 = computer ]; then
  env SACK_SEEDS=$4-$4 OFM_MONEY=$2 OFM_LAMBDA=$3 OFM_TRACE_MONEY=all $W/bin/edit --exact measure_computer --ignored --nocapture > $log 2>&1
else
  env SACK_SEEDS=$4-$4 OFM_MONEY=$2 OFM_LAMBDA=$3 OFM_TRACE_MONEY=user OFM_DELEGATE=1 OFM_TRACE_USER=1 $W/bin/edit --exact measure_user --ignored --nocapture > $log 2>&1
fi
rc=$?
echo "EXIT $rc" >> $log
echo "$(date +%T) $1 $2 $3 $4 rc $rc" >> $W/queue.log
