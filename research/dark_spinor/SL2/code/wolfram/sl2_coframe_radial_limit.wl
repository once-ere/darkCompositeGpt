(* DS-G98h. Check the coframe change of variables and the cosmological
   test by a symbolic Jacobian and independent adaptive integration. *)
new = {u1, u2, u3, v, w};
old = {u1/Sqrt[w], u2/Sqrt[w], u3/Sqrt[w], v/Sqrt[w], Sqrt[w]};
jacobian = Det[Table[D[old[[i]], new[[j]]], {i,5},{j,5}]];
If[FullSimplify[old[[4]]^3 old[[5]]^8 jacobian, w>0] =!= v^3/2, Exit[1]];
Print["Reduced radial density: ", v^3/2];

(* Rank of the boost block follows when every temporal column has two
   nonproportional cofactor vectors. Enumerate these vectors exactly. *)
witness[n_] := Module[{state=27, diag, cofs},
 diag=Table[Table[state=Mod[1664525 state+1013904223,2^32];
    4+Mod[state,3],{9}][[{1,5,9}]],{n^4}];
 cofs={#[[2]]#[[3]],#[[1]]#[[3]],#[[1]]#[[2]]}& /@ diag;
 Count[Partition[cofs,n], col_/;MatrixRank[col]>=2]
 ];
Do[If[witness[n]!=n^3,Exit[2]];
 Print["Nonparallel spatial columns by linear size: ",{n,witness[n]}],{n,{2,3,4}}];

(* Integrate one radial Gaussian by its Fourier transform. Wolfram's
   Erfi representation is independent of the Rust t quadrature. *)
Do[
 t=NIntegrate[v^3 Exp[-(1+c^2)v^2/2](1-I Erfi[c v/Sqrt[2]])/2,
     {v,0,12}, WorkingPrecision->25, PrecisionGoal->14];
 exact=1/(1+c^2)^2-I(3c+c^3)/(2(1+c^2)^2);
 If[Abs[t-exact]>10^-12,Exit[3]];
 Print["Cosmological phase and normalized transform: ",{c,N[t,15]}],
 {c,{0,1/4,1/2,1}}];
