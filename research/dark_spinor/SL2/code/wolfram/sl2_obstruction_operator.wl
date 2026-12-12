(* Independently verify the covariance bracketing witnesses. *)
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
(* Integrate partial amplitude weight in logarithmic mass. *)
density[z_?NumericQ] := Module[{beta,r,i},
  beta = Sqrt[1-Exp[-z]];
  r = 1/50-Exp[-z]/20-beta^2(-2+beta(z+2 Log[1+beta]))/(8 Pi^2);
  i = beta^3/(8 Pi);
  i/(Pi (r^2+i^2))];
mass = NIntegrate[density[z],{z,0,Log[4]},WorkingPrecision->25];
lower = mass/24;
Print["Partial spectral weight = ",N[mass,14],", Dirichlet lower bound = ",N[lower,14]];
spec = spectral[144]; masses = Rest[spec[[All,1]]]; amps = Rest[spec[[All,2]]];
cov[s_] := Total[amps/(s+masses)]/3;
(* Compute actual coefficients of the zero-extended normalized Dirichlet
   test with exact integration, then collect total four-dimensional
   energies using generating polynomials. *)
c[k_Integer] := Integrate[Cos[x] Cos[k x]/Pi,{x,-Pi/2,Pi/2}];
rayleigh[L_] := Module[{poly,weights,dir,dw},
  poly = Sum[c[k]^2 z^(k^2),{k,-L,L}];
  weights = CoefficientList[Expand[poly^4],z];
  dir = (Sum[z^(k^2),{k,1,L}])^4;
  dw = CoefficientList[Expand[dir],z];
  {Sum[N[weights[[i]]] cov[i-1],{i,Length[weights]}],
   (mass/3)^2 Sum[dw[[i]]/(i+3)^2,{i,Length[dw]}]}];
Do[With[{r=rayleigh[L]},Print["Radius=", L,": Rayleigh=",N[r[[1]],14],
  ", Dirichlet lower partial sum=",N[r[[2]],14]];
  If[r[[1]] <= lower, Exit[1]]],{L,{4,8}}];
