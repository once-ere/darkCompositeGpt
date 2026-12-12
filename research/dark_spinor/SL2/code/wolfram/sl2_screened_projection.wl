(* DS-B99g. Independently check the field elimination, shell integral,
   and amplitude residual at the last stored Rust iterate. The Gaussian
   polarization and exchange integral in the data are computed by Rust. *)
matrix = {{a + k, k}, {k, 1/f + k}};
{w, z, total} = {1/(a + k/(1 + f k)), 1/(1 + f k),
   f/(1 + f k) + 1/((1 + f k)^2 (a + k/(1 + f k)))};
inv = FullSimplify[Inverse[matrix], Assumptions -> a > 0 && f > 0 && k >= 0];
If[FullSimplify[{inv[[1, 1]] - w, inv[[2, 1]]/inv[[1, 1]] + 1 - z,
    {1, 1}.inv.{1, 1} - total}] =!= {0, 0, 0}, Exit[1]];
Print["Direct two-field inverse reproduces both covariance and vertex."];

(* Independent tensor-product Simpson quadrature. The sinh coordinate
   resolves the low-frequency scale. Above nu=6 the Gaussian pairing
   basis bounds the omitted integral below 10^-18 for the archived d. *)
shellPair = Compile[{{amp, _Real}, {n, _Integer}},
 Module[{dx = 0.2/n, dt = ArcSinh[200.]/n, xi, p2, t, nu, bb, gap,
   sx, st, sum = 0.},
  Do[
   xi = -0.1 + dx i; p2 = 4. + 6. xi;
   sx = If[i == 0 || i == n, 1., If[EvenQ[i], 2., 4.]];
   Do[
    t = dt j; nu = 0.03 Sinh[t]; bb = Exp[-p2 - nu nu];
    gap = 0.03 + amp bb;
    st = If[j == 0 || j == n, 1., If[EvenQ[j], 2., 4.]];
    sum += sx st 3. Sqrt[p2] bb gap 0.03 Cosh[t]/
      (2. Pi^3 (nu nu + xi xi + gap gap)),
    {j, 0, n}], {i, 0, n}];
  dx dt sum/9.]];
(* WolframKernel -script does not forward terminal arguments here. *)
archive = Environment["SL2_PROJECTION_SOURCE"];
If[!StringQ[archive], archive = "results/sl2_screened_projection_20.rust.csv"];
stream = OpenRead[archive];
lines = ReadList[stream, Record];
Close[stream];
divider = First[FirstPosition[StringStartsQ[lines, "frequency,"], True]];
readRow[line_] := ToExpression /@ StringSplit[StringReplace[line,
  RegularExpression["e([+-]?[0-9]+)"] -> "*^$1"], ","];
updates = readRow /@ lines[[2 ;; divider - 1]];
{amp, exchange, expectedPair, expectedResidual} = updates[[-1, {4, 5, 6, 7}]];
pair = shellPair[amp, 640];
residual = 6 exchange pair - amp;
If[!TrueQ[Abs[shellPair[amp, 320] - pair] < 10^-12 &&
   Abs[pair - expectedPair] < 2 10^-13 &&
   Abs[residual - expectedResidual] < 2 10^-12], Exit[2]];
Print["Amplitude, shell integral, and residual: ", N[{amp, pair, residual}, 15]];

(* The probe rows provide the Rust loop only. Reconstruct screening and
   vertex via the unreduced matrix inverse and compare componentwise.
   Setting the environment flag selects the second archived probe map. *)
alpha = If[Environment["SL2_TRANSVERSE_CHOICE"] === "1", 1/10, 0];
probes = readRow /@ Drop[lines, divider];
errors = Table[
  With[{eta = row[[1]], q = row[[2]], chi = row[[3]], kt = row[[4]]},
   With[{h = 1 + alpha q^2/((9/20)^2 + q^2)},
    With[{cov = Inverse[matrix /. {a -> q^2 + eta^2 + 9/100,
       f -> (7/10)/(1 + (eta/(3/20))^2), k -> (4/25) h^2 kt}]},
     Max[Abs[{1/(q^2 + 9/100 + (4/25) chi),
        h^2 {1, 1}.cov.{1, 1}, h (1 + cov[[2, 1]]/cov[[1, 1]])} - row[[5 ;; 7]]]]]]],
  {row, probes}];
If[Length[errors] != 6 || Max[errors] > 10^-9, Exit[3]];
Print["Largest screening or vertex difference over six probes: ", Max[errors]];
