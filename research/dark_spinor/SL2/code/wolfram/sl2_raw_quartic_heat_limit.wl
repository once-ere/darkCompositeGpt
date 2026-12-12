(* Independent Brillouin and Wick checks for the unsmoothed quartic scale. *)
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
density[u_?NumericQ, channel_] := Module[{ell, e, beta, re0, re, im},
  ell = (u/(1-u))^2; e = If[ell > 120, 0, Exp[-ell]];
  beta = Sqrt[1-e]; re0 = (-2 + beta (ell+2 Log[1+beta]))/(8 Pi^2);
  re = If[channel == 1, 1/50-e/20-beta^2 re0, 1/50-re0];
  im = If[channel == 1, beta^3, beta]/(8 Pi);
  2 u im/((1-u)^3 Pi (re^2+im^2))];
sa = NIntegrate[density[u, 1], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
sp = 50 + NIntegrate[density[u, 2], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
(* Integrate the temporal angle independently and test its elementary formula. *)
time = Integrate[1/(a+4 Sin[t/2]^2),{t,-Pi,Pi},Assumptions->a>0]/(2 Pi);
If[FullSimplify[time-1/Sqrt[a(a+4)],Assumptions->a>0] =!= 0,Exit[1]];
(* Divide the spatial octant according to its largest coordinate.
   Write the other two coordinates as y u and y v to resolve zero. *)
sector=Compile[{{c,_Real},{radius,_Real,2},{unit,_Real,2}},
 Module[{sum=0.,y=0.,u=0.,v=0.,a=0.},
  Do[y=radius[[i,1]];u=unit[[j,1]];v=unit[[k,1]];
     a=4(Sin[y/2]^2+Sin[y u/2]^2+Sin[y v/2]^2);
     sum+=radius[[i,2]] unit[[j,2]] unit[[k,2]] y^2 Exp[-2 c a]/Sqrt[a(a+4)],
    {i,Length[radius]},{j,Length[unit]},{k,Length[unit]}];
  3 sum/Pi^3]];
iii[c_] := sector[N[c],rule[48,0.,N[Pi]],rule[48,0.,1.]];
mean[{a_,p_}] := (2 Pi)^4(3 a^2+2 a p+3 p^2);
Do[With[{i=iii[c]},Print["c=",c,": I=",N[i,14]," scaled mean=",N[mean[i {sa,sp}/3],14]]],{c,{0,1}}];
Print["Heat dominated scaled mean = ",N[mean[{sa,sp}/(48 Pi^2)],14]];
(* Compute one finite periodic lattice independently using actual
   coordinate tuples and a vectorized spectral sum over all time modes. *)
n=17; h=N[2 Pi/n]; m=(n-1)/2;
spec=spectral[144]; {mass,amp,phase,vec}=Transpose[spec];
energy=N[(2 Sin[h Range[-m,m]/2]/h)^2];
counts=Counts[Flatten[Outer[Plus,energy,energy,energy]]];
counts=KeyDrop[counts,0.];
v[s_] := {Total[amp/(s+mass)],Total[phase/(s+mass)]};
lat[c_] := h^2 Total[KeyValueMap[Function[{s,num},
    num Exp[-2c h^2 s] Total[v /@ (s+energy)]],counts]]/(3(2 Pi)^4);
Print["n=17 with tau=(0,h²): scaled means = ",N[mean /@ (lat /@ {0,1}),14]];
