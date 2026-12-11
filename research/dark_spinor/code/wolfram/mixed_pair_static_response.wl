(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   Set DARK_STATIC_RESPONSE_MATRIX to the matrix exported by the Rust
   off_shell_gap binary with --static-matrix.
   "$kernel" -noprompt -script code/wolfram/mixed_pair_static_response.wl
   Compare stdout with results/mixed_pair_static_response_wolfram.txt. *)
(* DS-B48 and DS-B49. Solve the archived linearized system by direct
   factorization, independently of the Rust fixed-point iteration. *)
(* Read the coefficient matrix exported by the finite radial-grid Rust
   response solver. The environment variable supplies the exact text path. *)
path = Environment["DARK_STATIC_RESPONSE_MATRIX"];
If[!StringQ[path] || !FileExistsQ[path], Exit[1]];
lines = Rest[StringSplit[Import[path, "Text"], "\n"]];
If[Length[lines] != 96^2 || !VectorQ[lines, StringMatchQ[#, (DigitCharacter | "e" | "." | "+" | "-" | ",") ..]&], Exit[1]];
(* Validate numeric text before converting it to Wolfram expressions. Map
   scientific notation to Wolfram exponent syntax. *)
data = StringReplace[StringRiffle[lines, "},{"], "e" -> "*^"];
rows = ToExpression["{{" <> data <> "}}"];
If[!MatrixQ[rows, NumericQ] || Dimensions[rows] != {96^2, 5}, Exit[1]];
n = 1 + Max[rows[[All, 1]]];
If[Length[rows] != n^2 || n != 96, Exit[1]];
source = rows[[1 ;; -1 ;; n, 3]];
frozen = Partition[rows[[All, 4]], n];
feedback = Partition[rows[[All, 5]], n];
middle = {n/2, n/2+1};
surface[v_] := Mean[v[[middle]]];
response[j_] := surface[LinearSolve[IdentityMatrix[n]-j, source]]/surface[source];
norm[j_] := Max[(Abs[j].source)/source];
fixed = response[frozen];
full = response[feedback];
fixedNorm = norm[frozen];
fullNorm = norm[feedback];
If[Max[Abs[{fixed-4.417428490066, full-4.464806627738,
    fixedNorm-0.773648638999, fullNorm-0.776065325429}]] > 10^-8, Exit[1]];
Print["DS-B48 frozen_log_response=", fixed, " feedback_log_response=", full];
Print["DS-B49 frozen_weighted_norm=", fixedNorm, " feedback_weighted_norm=", fullNorm];
