(* Check a translation-invariant two-sample Nambu 2PI variation, then use
   the analytic subtracted log determinant for the stationary shell. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
g = {{{a,b},{c,d}},{{e,f},{h,j}}};
free = {DiagonalMatrix[{I w1-xi1,I w1+xi1}],DiagonalMatrix[{I w2-xi2,I w2+xi2}]};
weight={u1,u2};
plus=weight.g[[All,1,2]];
minus=weight.g[[All,2,1]];
sigma={{0,-lambda plus},{-lambda minus,0}};
functional=Total[Table[weight[[k]] (Log[Det[g[[k]]]]-Tr[free[[k]].g[[k]]]),{k,2}]] -
  lambda plus minus;
variations = Table[D[functional,g[[k,row,col]]] -
  weight[[k]] (Inverse[g[[k]]]-free[[k]]+sigma)[[col,row]],
  {k,2},{row,2},{col,2}];
check["DS-B20", And@@(Together[#]===0& /@ Flatten[variations]),
  "bilocal Nambu functional variation gives the Dyson equation"];

(* Signs in the Dyson inverse and in the anomalous Matsubara integral. *)
dyson = {{I w-xi,x},{x,I w+xi}};
integrand = Inverse[dyson][[1,2]];
sameAnomalous = Together[integrand-x/(w^2+xi^2+x^2)]===0;
energy = Sqrt[xi^2+x^2];
sameFrequencyIntegral = FullSimplify[
  Integrate[x/(w^2+xi^2+x^2),{w,-Infinity,Infinity}]/(2 Pi) == x/(2 energy),
  Assumptions->x>0 && Element[xi,Reals]];
pair=x ArcSinh[1/x];
w0=-(Sqrt[1+x^2]-1+x pair);
twoPi=w0+2 x pair-lambda pair^2;
hs=w0+x^2/lambda;
check["DS-B21", sameAnomalous && TrueQ[sameFrequencyIntegral] &&
  Expand[hs-twoPi-(x-lambda pair)^2/lambda]===0,
  "reduced 2PI stationary gap and potential agree with HS"];
lambda0=5/(2 Pi^2) (4 Pi/30) Log[5];
x0=Csch[1/lambda0];
Print["x, pair, omega2pi: ", N[{x,pair,twoPi}/.{x->x0,lambda->lambda0},14]];
