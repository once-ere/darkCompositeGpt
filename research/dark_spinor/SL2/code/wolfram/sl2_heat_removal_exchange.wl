(* Independent original-numerator ball check for the heat-removed exchange. *)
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
triangle = Compile[{{q, _Real}, {k, _Real}, {theta, _Real}, {nodes, _Real, 2}},
  Module[{kx = k Sin[theta], kz = k Cos[theta], x = 0., y = 0., z = 0.,
    ax = 0., az = 0., bx = 0., bz = 0., cx = 0., cz = 0.,
    h = 0., d = 0., coeff = 0., t11 = 0., t14 = 0., t22 = 0.},
    Do[x = nodes[[a, 1]]; y = (1 - x) nodes[[b, 1]];
      z = (1 - x) (1 - nodes[[b, 1]]);
      ax = (1 - x) kx; az = y q + (1 - x) kz;
      bx = -x kx; bz = -(1 - y) q - x kz;
      cx = -x kx; cz = y q - x kz;
      h = x y (kx^2 + (q + kz)^2) + x z k^2 + y z q^2;
      d = ax bx + az bz - ax cx - az cz - bx cx - bz cz + h;
      coeff = nodes[[a, 2]] nodes[[b, 2]] (1 - x)/(.25 + h);
      t11 += coeff (d + 2 (ax + bx) cx);
      t14 += coeff (-ax bz + az bx + (ax + bx) cz + (az + bz) cx);
      t22 += coeff d, {a, Length[nodes]}, {b, Length[nodes]}];
    (.5/(2 Pi^2))^2 (t11^2 + t14^2 + 2 t22^2)/3]];
spec=spectral[144]; beta=N[{12 sa+4 sp,12 sp+4 sa}/(48 Pi^2)];
p=.5; mass=.5; m2=mass^2; q=1.;
angular=rule[36,0.,N[Pi]]; radial=rule[72,0.,2.]; nodes=rule[40,0.,1.];
{nu,amps,phases,vec}=Transpose[spec];
cov[s_] := {Total[amps/(s+nu)],Total[phases/(s+nu)]}/3;
kernel[k_,theta_] := Module[{sp,t,a,dp,dm,den,change,ell,changeA,dv,sum,diff},
  sp=(k Sin[theta])^2; t=k Cos[theta]; a=m2+k^2;
  dp=m2+sp+(p-t)^2; dm=m2+sp+(-p-t)^2; den=dp dm;
  change=2 beta sp cov[k^2]^2; sum=Total[change]; diff=change[[1]]-change[[2]];
  ell=sp+(q+t)^2; changeA=2 beta[[1]] sp (Total[amps/(ell+nu)]/3)^2;
  dv=Total[vec/(k^2+nu)];
  k^3 Sin[theta]^2/(4 Pi^3) {
    -mass diff ((1/dp+1/dm)/2-1/a),
    sum ((a-p^2-2sp/3)/den-(a-2sp/3)/a^2),
    sum ((a+p^2-2t^2)/den-(a-2t^2)/a^2),
    diff 2 mass p/den,
    -changeA dv triangle[q,k,theta,nodes]}];
answer=Total[Flatten[Table[radial[[i,2]] angular[[j,2]] kernel[radial[[i,1]],angular[[j,1]]],
  {i,Length[radial]},{j,Length[angular]}],1]];
Print["Zero heat, k<2: ",InputForm[answer]];
If[Max[Abs[answer-{-2.153591737640,-10.673001885697,-3.230192919836,-8.810966208651,-.012446544761}]]>10^-8,Exit[1]];
