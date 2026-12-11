(* From dark_spinor under research, run in Terminal:
   export DARK_SPINOR_FIGURE_DIR="$(mktemp -d)"
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/figures.wl
   This writes BCS tables to DARK_SPINOR_FIGURE_DIR. Compare the text
   report with results/figures_wolfram.txt and tables with figures/*.csv. *)
(* Sample the two dimensionless DS-B01 curves using only the Wolfram kernel.
   The wrapper supplies a staging directory for CSV output. *)
out = Environment["DARK_SPINOR_FIGURE_DIR"];
If[!StringQ[out] || !DirectoryQ[out], Print["Missing figure output directory."]; Exit[1]];

(* Sample the positive dimensionless shell coupling in steps of 1/200. The
   potential grid separately includes the analytic stationary point. *)
lambdaValues = Range[10, 200]/200;
gapRatio[lambda_] := Csch[1/lambda];
gapRows = N[({#, gapRatio[#]} & /@ lambdaValues), 16];

(* x=|Delta|/omega_c, lambda=N(0)G. Analytic integral from zero to one
   of Sqrt[t^2+x^2]-t. The zero-gap point is handled by its limit. *)
lambda0 = 1/2;
integral[0] = 0;
integral[x_] := (Sqrt[1 + x^2] - 1 + x^2 ArcSinh[1/x])/2;
potential[x_] := x^2/lambda0 - 2 integral[x];
minimum = gapRatio[lambda0];
potentialRows = N[({#, potential[#]} & /@ SortBy[Append[Range[0, 160]/200, minimum], N]), 16];
benchmarkRows = N[{{lambda0, minimum, potential[minimum]}}, 16];

(* Serialize ordinary decimal CSV directly. Export can initialize format
   services on this installation even for a plain table. *)
numberText[x_] := StringReplace[ToString[N[x, MachinePrecision], InputForm], "*^" -> "e"];
writeCSV[name_, header_, rows_] := Module[{dest, stream},
  dest = FileNameJoin[{out, name}];
  stream = OpenWrite[dest];
  If[stream === $Failed, Print["Cannot write " <> name]; Exit[1]];
  WriteString[stream, StringRiffle[header, ","], "\n"];
  Scan[(WriteString[stream, StringRiffle[numberText /@ #, ","], "\n"] &), rows];
  Close[stream];
  Print["Sampled " <> ToString[Length[rows]] <> " rows: " <> name];
];
writeCSV["bcs_gap_curve.csv", {"lambda", "gap_ratio"}, gapRows];
writeCSV["bcs_potential.csv", {"gap_ratio", "omega_ratio"}, potentialRows];
writeCSV["bcs_benchmark_point.csv", {"lambda", "gap_ratio", "omega_ratio"}, benchmarkRows];
