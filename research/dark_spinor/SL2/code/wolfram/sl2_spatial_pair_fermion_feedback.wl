(* Independently verify fixed-momentum Ward and finite-loop feedback. *)
(* Diagonalize the orthonormal Legendre recurrence matrix. The first
   components of its normalized eigenvectors give Gauss weights. *)
rule[n_, a_, b_] := Module[{off, matrix, eig, vec},
  off = N[Table[j/Sqrt[4 j^2 - 1], {j, n - 1}]];
  matrix = DiagonalMatrix[off, 1] + DiagonalMatrix[off, -1];
  {eig, vec} = Eigensystem[matrix];
  Transpose[{(a + b + (b - a) eig)/2, (b - a) vec[[All, 1]]^2}]];
(* Positive measures in the reference logarithmic mass coordinate.
   Each entry gives squared spectral mass followed by amplitude,
   phase and transverse-vector weights in this order. *)
spectral[n_] := Prepend[Cases[rule[n, 0., 1.], {u_, w_} :>
  Module[{ell, beta, ln, v, re0, a, p, t, im, jac},
    ell = (u/(1-u))^2;
    If[ell > 700., Nothing,
      beta = Sqrt[1 - Exp[-ell]]; ln = ell + 2 Log[1 + beta]; v = beta - beta^3/3;
      re0 = (-2 + beta ln)/(8 Pi^2);
      a = .02 - .05 Exp[-ell] - beta^2 re0; p = .02 - re0;
      t = .01 - (-16/9 + 2 beta^2/3 + v ln)/(8 Pi^2);
      im = {beta^3, beta, v}/(8 Pi); jac = 2 u/(1-u)^3;
      Prepend[w jac im/(Pi ({a, p, t}^2 + im^2)), Exp[ell]]]]],
  {0., 0., 50., 100.}];
id=IdentityMatrix[4];
g=Join[Table[KroneckerProduct[PauliMatrix[2],PauliMatrix[i]],{i,3}],
  {KroneckerProduct[PauliMatrix[1],IdentityMatrix[2]]}];
g5=Dot@@g;
slash[p_] := Sum[p[[i]] g[[i]],{i,4}];
prop[p_] := (id/2-I slash[p])/(1/4+p.p);
p0={3/10,-7/10,9/10,1/2}; q0={1/5,1/2,-3/10,1}; k0={1/2,2/5,1/10,-7/10};
x=prop[p0-k0]; y=prop[p0+q0-k0];
If[y.(I slash[q0]).x-(x-y) =!= ConstantArray[0,{4,4}],Exit[1]];
Print["Explicit gamma-matrix Ward check at oblique transfer: exact."];

(* Evaluate the direct four-dimensional sum by grouping spatial shells.
   Grouping by the norm is legitimate only for these symmetric probes. *)
spec=spectral[144]; {masses,amps,phases,vectors}=Transpose[spec];
spCounts=Counts[Flatten[Outer[Plus,Range[-10,10]^2,Range[-10,10]^2,Range[-10,10]^2]]];
spCounts=KeyDrop[spCounts,0]; maxT=24;
slope={12*.15949127698917784+4*.42308492237813516,
  12*.42308492237813516+4*.15949127698917784};
answer=Total[KeyValueMap[Function[{s,count},
  Total[Table[With[{z=s+t^2, pp=.25+s+(.5-t)^2, pm=.25+s+(-.5-t)^2},
    With[{weights=-Exp[-s/2] slope {Total[amps/(z+masses)],Total[phases/(z+masses)]}^2/9},
      With[{sum=Total[weights],dif=weights[[1]]-weights[[2]]},
        count {-dif/(2 pp), sum (.25+z-.25-2 s/3)/(pp pm),
          sum (.25+z+.25-2 t^2)/(pp pm), dif/(2 pp pm)}/(2 Pi)^4]]],{t,-maxT,maxT}]]],
    spCounts]];
Print["cutoff K0=24: (mass,V1,V4,bivector)=",InputForm[answer]];
If[Max[Abs[answer-{-2.659262490468,-1.938992516388,-4.060116498664,1.367444327699}]]>1*^-9,Exit[1]];
