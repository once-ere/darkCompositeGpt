(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/zeugon_relic_curve.wl
   Compare stdout with results/zeugon_relic_curve_wolfram.txt. *)
(* Read the CVODE table directly to avoid initializing front-end format services. *)
directory = Environment["ZEUGON_RELIC_FIGURE_DIR"];
If[!StringQ[directory], directory = FileNameJoin[{DirectoryName[$InputFileName], "..", "..", "figures"}]];
(* Require the archived CVODE column names and sample count before parsing
   the numeric data. *)
records = ReadList[FileNameJoin[{directory, "zeugon_relic_curve.csv"}], Record];
If[Length[records] =!= 18 || First[records] =!= "mass_tev,tree_omega_h2,coulomb_omega_h2", Exit[1]];
data = (StringSplit[#, ","] & /@ Rest[records]);
If[Dimensions[data] =!= {17, 3} || !And @@ (StringMatchQ[#, RegularExpression["[0-9]+(\\.[0-9]+)?"]] & /@ Flatten[data]), Exit[1]];
data = Map[ToExpression, data, {2}];
If[data[[All,1]] =!= Range[6,22] ||
   !And @@ Thread[data[[All,2]] > data[[All,3]]] ||
   !And @@ Thread[Differences[data[[All,2]]] > 0] ||
   !And @@ Thread[Differences[data[[All,3]]] > 0], Exit[1]];
(* Compare the assumed abundance with adjacent sampled masses in each
   reaction model. The test verifies bracketing by the table. *)
target = 0.120;
If[!(data[[3,2]] < target < data[[4,2]] && data[[12,3]] < target < data[[13,3]]), Exit[1]];
Print["DS-G51 checked 17 CVODE sample masses, both monotone curves and the target bracketing grids."];
