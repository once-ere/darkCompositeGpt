# Provenance: Wolfram figure-export handoff

## Purpose

This note satisfies the project rule for a research stage that exceeded 360 seconds. It records the exact command, why the figure stage matters, what was observed, and how to resume without claiming unverified output.

## Command and inputs

The command was:

```text
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -run 'Get["/Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/code/wolfram/figures.wl"]; Exit[]' > research/dark_spinor/results/figures_wolfram.txt 2>&1
```

Input source: `research/dark_spinor/code/wolfram/figures.wl`. The script was meant to export one gap curve and one mean-field potential curve as PDF and PNG. These outputs are required for the project's requested model figures.

## Timeline and observations

- The command was started on 10 December 2026 at approximately 09:03 local time (America/Los_Angeles).
- At 17:16 UTC (09:16 local) it had exceeded 360 seconds; the output log remained zero bytes and the figure directory remained empty.
- Two Ctrl-C writes to the retained command session did not stop it. An end-of-input attempt then reported that stdin was closed.
- The active stage was abandoned and work continued on other deliverables, as the project rule directs. The precise cause of the process stall is unknown.

## Status labels

| ID | Claim | Status | Evidence |
|---|---|---|---|
| H-C01 | The named direct WolframKernel command was issued. | computed | Command record above and command session |
| H-C02 | At inspection time the output log had zero bytes and no figure files existed. | computed | Filesystem listing at 17:16 UTC |
| H-C03 | The figure stage exceeded 360 seconds. | computed | Start and inspection timestamps |
| H-A01 | Splitting plotting and export into separate fresh app calls is the proposed next diagnostic step. | assumed | Recovery plan; not yet executed |

## Limits

No figure, plotted value, or export success is claimed. The program has not been diagnosed, and the project needs a fresh Wolfram run before the figures can be used. The stalled process could not be interrupted through the retained closed-input command session; no process-wide kill was attempted.
