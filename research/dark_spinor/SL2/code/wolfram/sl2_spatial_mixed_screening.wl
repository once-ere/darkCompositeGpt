(* Independent finite-ball integral for the mixed screening correction.
   Momenta outside the ball are included in the Rust replay. *)
(* Diagonalize the orthonormal Legendre recurrence matrix. The first
   components of its normalized eigenvectors give Gauss weights. *)
rule[n_, a_, b_] := Module[{off, matrix, eig, vec},
  off = N[Table[j/Sqrt[4 j^2 - 1], {j, n - 1}]];
  matrix = DiagonalMatrix[off, 1] + DiagonalMatrix[off, -1];
  {eig, vec} = Eigensystem[matrix];
  Transpose[{(a + b + (b - a) eig)/2, (b - a) vec[[All, 1]]^2}]];
(* Spectral measure in the logarithmic mass coordinate ell, with
   ell=(u/(1-u))^2 as in the reference. The vector starts with a
   massless atom and the amplitude spectral measure has no atom. *)
spectral[n_] := Prepend[Cases[rule[n, 0., 1.], {u_, w_} :>
    Module[{ell, beta, l, t, re0, rev, rea, ima, imv, jac},
      ell = (u/(1 - u))^2;
      If[ell > 700., Nothing,
      beta = Sqrt[1 - Exp[-ell]];
      l = ell + 2 Log[1 + beta];
      t = beta - beta^3/3;
      re0 = (-2 + beta l)/(8 Pi^2);
      rev = .01 - (-16/9 + 2 beta^2/3 + t l)/(8 Pi^2);
      rea = .02 - .05 Exp[-ell] - beta^2 re0;
      ima = beta^3/(8 Pi);
      imv = t/(8 Pi);
      jac = 2 u/(1 - u)^3;
      {Exp[ell], w jac ima/(Pi (rea^2 + ima^2)), w jac imv/(Pi (rev^2 + imv^2))}]]],
    {0., 0., 100.}];
(* Directly integrate the shifted Dirac trace. The reversed orientation
   gives the same tensor by charge conjugation. Only row 1 and the two
   equal transverse diagonals 22 and 33 enter the projector trace. *)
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
(* The phase density needed for the common quartic derivative. *)
phase[n_] := Prepend[Cases[rule[n,0.,1.],{u_,w_} :> Module[{ell,beta,re,im,jac},
  ell=(u/(1-u))^2;
  If[ell>700.,Nothing,
    beta=Sqrt[1-Exp[-ell]];
    re=.02-(-2+beta(ell+2 Log[1+beta]))/(8 Pi^2);
    im=beta/(8 Pi); jac=2 u/(1-u)^3;
    {Exp[ell],w jac im/(Pi(re^2+im^2))}]]],{0.,50.}];
spec=spectral[144]; ph=phase[144];
site[table_] := Module[{masses,weights,kernel},
  {masses,weights}=Transpose[table];
  kernel[r_?NumericQ] := r^2 Exp[-r^2/2] Total[weights/Sqrt[r^2+masses]]/(12 Pi^2);
  NIntegrate[kernel[r],{r,0,1,4,16},Method->{"GlobalAdaptive","SymbolicProcessing"->0},
    AccuracyGoal->11,PrecisionGoal->10]];
va=site[spec[[All,{1,2}]]]; vp=site[ph]; slope=12 va+4 vp;
Print["Smoothed site variances: ",InputForm[{va,vp}]];
(* Keep a finite independent loop benchmark, with the original triangle
   numerator. The Rust program also computes the whole radial integral. *)
ball[q_, n_] := Module[{theta,radius,points},
  theta=rule[n,0.,N[Pi]]; radius=rule[2 n,0.,2.]; points=rule[n,0.,1.];
  Sum[With[{k=radius[[i,1]],wk=radius[[i,2]]},
    With[{dt=Total[spec[[All,3]]/(k^2+spec[[All,1]])]},
      Sum[With[{phi=theta[[j,1]],wa=theta[[j,2]]},
        With[{sp=(k Sin[phi])^2},
          With[{ell=sp+(q+k Cos[phi])^2},
            wk wa k^3 Sin[phi]^2 dt slope Exp[-sp/2]
              (Total[spec[[All,2]]/(ell+spec[[All,1]])]/3)^2
              triangle[q,k,phi,points]/(4 Pi^3)]]],
        {j,Length[theta]}]]], {i,Length[radius]}]];
checks=ball[#,28]& /@ {1.,2.};
Print["Derivative of the mixed diagram on k<2 at q=(1,2): ",InputForm[checks]];
If[Max[Abs[checks-{.005049115581,.005068602641}]]>10^-9,Exit[1]];
