#!/bin/bash
# publish.sh: copies tools and raw rows into the report worktree and (re)writes the single result commit.
W=$(dirname "$(readlink -f "$0")"); O=$W/rep/board-sack; mkdir -p $O
cp $W/job.sh $W/queue.txt $W/analyze3.py $W/analyze4.py $W/rule3.txt $W/publish.sh $O/
cp $W/chk/src-tauri/crates/season-harness/tests/measure_board_sack.rs $W/chk/src-tauri/crates/ofm_core/src/finances/scratch_money.rs $O/
(cd $W/chk && git diff) > $O/scratch-edits.diff
: > $W/rows.txt; : > $W/weeks.txt
for f in $W/logs/user_*.log; do
  grep -q '^EXIT 0$' $f || continue
  echo "### $(basename $f .log)" | tee -a $W/rows.txt >> $W/weeks.txt
  grep -E '^(DIVISIONS|CAREER_START|CAREER_END|SACKED|USEASON|DRIFTU|EXIT)' $f >> $W/rows.txt
  grep '^WEEK' $f >> $W/weeks.txt
done
gzip -9nc $W/rows.txt > $O/user-rows.txt.gz; gzip -9nc $W/weeks.txt > $O/user-weeks.txt.gz
cd $W/rep; cp $W/RESULT.md .; git add RESULT.md board-sack
amend=; [ "$(git log -1 --format=%s)" = "chore(cloud): result of wboard-6-q2-30dec" ] && amend=--amend
git commit -q $amend -m "chore(cloud): result of wboard-6-q2-30dec" -m "Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01RNZmjW8KbUerK6U7kVHsAa"
git push -f -u origin cloud-run/wboard-6-q2-30dec 2>&1 | tail -3
