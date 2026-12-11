(* DS-B48 and DS-B49. Solve the archived linearized system by direct
   factorization, independently of the Rust fixed-point iteration. *)
path = Environment["DARK_STATIC_RESPONSE_MATRIX"];
If[!StringQ[path] || !FileExistsQ[path], Exit[1]];
lines = Rest[StringSplit[Import[path, "Text"], "\n"]];
If[Length[lines] != 96^2 || !VectorQ[lines, StringMatchQ[#, (DigitCharacter | "e" | "." | "+" | "-" | ",") ..]&], Exit[1]];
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
