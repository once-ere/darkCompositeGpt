(* Direct angular and chi-square replay of the spacelike coefficient tail. *)
(* Diagonalize the orthonormal Legendre recurrence matrix. The first
   components of its normalized eigenvectors give Gauss weights. *)
rule[n_, a_, b_] := Module[{off, matrix, eig, vec},
  off = N[Table[j/Sqrt[4 j^2 - 1], {j, n - 1}]];
  matrix = DiagonalMatrix[off, 1] + DiagonalMatrix[off, -1];
  {eig, vec} = Eigensystem[matrix];
  Transpose[{(a + b + (b - a) eig)/2, (b - a) vec[[All, 1]]^2}]];
(* In this replay lambda=sin(theta)^2. Partition theta geometrically
   near zero to resolve the threshold-dependent angular boundary layer. *)
pr=1/2-1/Pi;
vRule=rule[36,0.,1.];
rRule=Join@@(rule[32,#[[1]],#[[2]]]& /@ Partition[{0.,.5,1.,2.,4.,8.,16.},2,1]);
r2=rRule[[All,1]]^2;
vr=rRule[[All,2]] Sqrt[2/Pi] r2 Exp[-r2/2];
survival[x_] := Module[{theta,middle,rows},
  middle=Select[N[2.^Range[-8,24]/x],#<Pi/2&];
  theta=Join@@(rule[22,#[[1]],#[[2]]]& /@ Partition[Join[{0.},middle,{N[Pi/2]}],2,1]);
  rows=Map[Function[t,With[{a=Sin[t[[1]]],c=Cos[t[[1]]]},
    With[{dens=2 a c^2/(Pi pr Sqrt[1+a^2])},
      t[[2]] dens Total[Map[Function[v,With[{u=v[[1]]^2},
        With[{q=((a(1-u)+u/a)/x)^2 r2},
          v[[2]] Total[vr q (2+q)/(1+q)^2]]]],vRule]]]]],theta];
  Total[rows]];
coef=12/(5 Pi pr);
Print["Product-tail coefficient = ",N[coef,15],", Gaussian fluctuation variance = ",N[coef/4,15]];
Scan[Function[pair, With[{x=pair[[1]],ref=pair[[2]],answer=survival[pair[[1]]]},
  Print["x=",x,": survival=",N[answer,14],", scaled=",N[x^2 answer/Log[x],14]];
  If[!NumberQ[answer] || Abs[answer-ref]>2*^-9,Exit[1]]]],
  {{10.,.08308159609727},{100.,.001801541270377},{1000.,.00002769790155912}}];
