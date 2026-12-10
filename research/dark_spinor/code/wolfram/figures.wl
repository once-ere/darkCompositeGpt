(* Reproducible dimensionless BCS figures for the selected illustrative
   finite-density model. No physical parameters or cosmological fit are used.
   Run with the Wolfram application/kernel or WolframScript application. *)

ClearAll[root, outDir, lambda, gapRatio, delta, n0, cutoff, coupling,
  integral, omegaDiff, gapPlot, omegaPlot];
root = ExpandFileName[FileNameJoin[{DirectoryName[$InputFileName], "../../../../"}]];
outDir = FileNameJoin[{root, "research", "dark_spinor", "figures"}];
If[!DirectoryQ[outDir], CreateDirectory[outDir, CreateIntermediateDirectories -> True]];

(* In weak-coupling BCS mean field, lambda=N(0)G and
   Delta/omega_c=1/Sinh[1/lambda]. Both axes are dimensionless. *)
gapRatio[lambda_?NumericQ] := 1/Sinh[1/lambda];
gapPlot = Plot[gapRatio[lambda], {lambda, 0.05, 1.0},
  Frame -> True,
  FrameLabel -> {Style["lambda = N(0) G (dimensionless)", 13],
    Style["Delta / omega_c", 13]},
  PlotLabel -> Style["Weak-coupling BCS gap (illustrative)", 14],
  PlotStyle -> Directive[RGBColor[0.12, 0.34, 0.62], AbsoluteThickness[2.4]],
  FrameStyle -> Directive[Black, 12],
  GridLines -> Automatic,
  PlotRange -> All,
  ImageSize -> 520
];

(* Dimensionless potential difference for N(0)=1, omega_c=1, G=0.5.
   The closed integral is written analytically to avoid a numerical ODE. *)
n0 = 1.; cutoff = 1.; coupling = 0.5;
integral[delta_?NumericQ] := If[delta == 0, 0,
  1/2 (cutoff Sqrt[cutoff^2 + delta^2] - cutoff^2 +
    delta^2 Log[(cutoff + Sqrt[cutoff^2 + delta^2])/delta])
];
omegaDiff[delta_?NumericQ] := delta^2/coupling - 2 n0 integral[delta];
omegaPlot = Plot[omegaDiff[delta], {delta, 0, 0.8},
  Frame -> True,
  FrameLabel -> {Style["Delta / omega_c", 13],
    Style["[Omega(Delta)-Omega(0)] / [N(0) omega_c^2]", 13]},
  PlotLabel -> Style["BCS mean-field potential, N(0)G=0.5 (illustrative)", 14],
  PlotStyle -> Directive[RGBColor[0.72, 0.25, 0.18], AbsoluteThickness[2.4]],
  FrameStyle -> Directive[Black, 12],
  GridLines -> Automatic,
  PlotRange -> All,
  ImageSize -> 520
];

Export[FileNameJoin[{outDir, "bcs_gap_curve.pdf"}], gapPlot];
Export[FileNameJoin[{outDir, "bcs_gap_curve.png"}], gapPlot, ImageResolution -> 180];
Export[FileNameJoin[{outDir, "bcs_potential.pdf"}], omegaPlot];
Export[FileNameJoin[{outDir, "bcs_potential.png"}], omegaPlot, ImageResolution -> 180];
Print["DS-F01 exported bcs_gap_curve.pdf/.png from Delta/omega_c=1/Sinh[1/lambda]."];
Print["DS-F02 exported bcs_potential.pdf/.png for N(0)=1, omega_c=1, G=0.5."];
Print["NOTICE: both plots are dimensionless illustrations; no cosmological or particle-physics prediction is fitted."];
