# Provenance: audit turn time limit

<!-- CLAIMS: A5-001 -->
On 10 December 2026 the audit turn exceeded rule A5's 360-second limit. Work already completed was preserved on main. The attempt below was a separate diagnostic of the earlier Wolfram graphics hang. It attempted to evaluate the current figure program to see whether the original exports could finish on this Mac.

<!-- CLAIMS: A5-002 -->
```sh
gtimeout 45 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/figures.wl\"];Exit[]"
```

<!-- CLAIMS: A5-003 -->
The command was launched from the darkCompositeGpt repository. Its timeout sent a terminating signal, but the kernel remained live. The process listing showed the matched kernel at roughly three minutes. PID 40682 was checked against the full figure command and stopped with a kill signal. The shell returned 137. The temporary capture stayed empty and the figure directory contained no exported files.

<!-- CLAIMS: A5-004 -->
The other command below checks the spin-group algebra needed for the Lord association and the residual gauge-group construction. It ran to completion and printed four passing checks. The checked source and retained output are in commit f1315ff.

<!-- CLAIMS: A5-005 -->
```sh
draft=/tmp/dark-spin-group.IcgeUn
gtimeout -k 5 345 \
  /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$draft/spin_group_checks.wl\"];Exit[]" \
  > "$draft/spin_group_checks_wolfram.txt" 2>&1
```

<!-- CLAIMS: A5-006 -->
The same run can use the published source path under research/dark_spinor/code/wolfram. Set both the timeout and the forced termination grace period within the stage's time budget. The final graphics remain pending.
