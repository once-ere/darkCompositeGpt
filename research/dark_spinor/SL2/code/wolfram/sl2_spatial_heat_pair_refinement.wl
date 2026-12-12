(* Independent temporal reflection and spatial heat checks. *)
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
spec = spectral[144];
{masses,amps,phases,vectors} = Transpose[spec];
(* Positive images of the one-dimensional Green kernel, integrated
   against the specified spectral weights. *)
decay[x_] := If[x > 300., 0., Exp[-x]];
periodic[w_,h_,t_] := Module[{e,den},
  e = If[h == 0, w, 2 ArcSinh[h w/2]/h];
  den = 2 w Sqrt[1+(h w/2)^2];
  (decay[e t]+decay[e (2 Pi-t)])/(den(1-decay[2 Pi e]))];
heat[n_] := Module[{limit,h,dir,vectors,vals,mult,kernel},
  limit = If[n==Infinity,12,(n-1)/2]; h = If[n==Infinity,0,N[2 Pi/n]];
  dir = If[h==0,N[Range[0,limit]^2],4 Sin[h Range[0,limit]/2]^2/h^2];
  vectors = Rest[Flatten[Table[{a,b,c},{a,0,limit},{b,a,limit},{c,b,limit}],2]];
  mult[v_] := 6 2^Count[v,Except[0]]/(Times@@(Factorial/@Values[Counts[v]]));
  kernel[v_] := Module[{sp,g},
    sp = Total[dir[[v+1]]];
    g = Map[periodic[#,h,0.]&, Sqrt[sp+masses]];
    mult[v] Exp[-sp/2] {g.amps,g.phases}];
  Total[kernel/@vectors]/(3(2 Pi)^3)];
Do[Print["n=",n,": smoothed variances=",InputForm[heat[n]]],{n,{9,17,Infinity}}];

(* Compare the direct Fourier expression against the two-image form
   for a fixed lattice spectral mass. The test points are on one side
   of the temporal reflection. *)
n=9; h=N[2 Pi/n]; ts=h {1,2,3}; w=Sqrt[2.];
image=Table[periodic[w,h,ti+tj],{ti,ts},{tj,ts}];
direct=Table[Sum[Cos[k(ti+tj)]/(w^2+4 Sin[h k/2]^2/h^2),{k,-4,4}]/(2 Pi),
  {ti,ts},{tj,ts}];
If[Max[Abs[image-direct]]>10^-13,Exit[1]];
v={1,-2,7/10}; result=v.image.v;
Print["Reflected form n=9 and omega²=2: ",N[result,14]];
If[result<=0 || Abs[result-.005317848495]>10^-10,Exit[1]];
