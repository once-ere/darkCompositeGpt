(* DS-B99w. Exact analytic Pauli–Villars double difference and
   high-precision continuation on the phase-matched coupling. *)
f[y_]:=y Log[y]-2(y+1)Log[y+1]+(y+2)Log[y+2];
critical=16Pi^2/(3Log[2]);
Print["Critical kappa Lambda squared: ",N[critical,18]];
Do[
 h=1/n; lam=1/h; phase=32/h^5;
 g=3 phase lam^2/(32 Pi^2);
 y0=y/.FindRoot[N[g,78] f[y]==1,{y,N[g-1,78]},
  WorkingPrecision->78,PrecisionGoal->35];
 gap=32Pi^2/(3lam^2 f[1/(4lam^2)]);
 t=h^2/(2 gap h^5);
 Print["n=",n," kappa phase, kappa fixed gap, gap/Lambda, phase exponent: ",
   N[{phase,gap,Sqrt[y0],h^-4 Min[t^2,1]},17]],
 {n,{4,16,64,256}}
];

(* In the phase witness the aligned boost blocks are rank one.
   Opposite blocks annihilate each other and the surviving entry grows
   as the fourth power of the length of this multiplication chain. *)
qp={{1,1},{1,1}}; qm={{1,-1},{-1,1}};
If[qp.qm=!=ConstantArray[0,{2,2}],Exit[1]];
target=MatrixPower[qp,4];
Print["Opposite boost product: ",qp.qm," target boost slope: ",target[[1,2]]+target[[2,1]]];
