# Handoff: Wolfram figure export exceeded the stage limit

**Date:** 10 December 2026  
**Stage:** Exporting the dimensionless BCS figures  
**Status:** No figures were produced; the export stage is handed off for diagnosis.

## Command

```text
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -run 'Get["/Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/code/wolfram/figures.wl"]; Exit[]' > research/dark_spinor/results/figures_wolfram.txt 2>&1
```

The script is intended to export `bcs_gap_curve.pdf/.png` and `bcs_potential.pdf/.png` from the dimensionless formulas documented in its comments. These figures matter because the task asks for program-generated plots alongside the model analysis.

## Observed state

- The stage ran longer than the project's 360-second limit.
- At 17:16 UTC on 10 December 2026, `results/figures_wolfram.txt` was empty and `figures/` contained no output files.
- Sending Ctrl-C through the retained command session did not stop it. A subsequent end-of-input attempt reported that the session's standard input was already closed.
- The cause of the stall is unknown. No claim is made that the plotting expression, export format, or application itself is responsible.

## Resume steps

1. Start a fresh Wolfram process only through `/Applications/Wolfram.app` or `/Applications/WolframScript.app`.
2. Run each plot and each export separately, first writing a short progress line to the log before the plot.
3. If an export still stalls, reduce the plot to a small sample of points and inspect `Plot` separately from `Export`; then export PDF before PNG.
4. Verify every produced file exists, inspect the axis labels and curves, and only then cite figure IDs in the paper.

Until those steps succeed, the BCS plot outputs remain **NOT COMPUTED / NOT EXPORTED** and must not be cited as completed figures.
