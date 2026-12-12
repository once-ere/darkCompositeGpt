(* Independent symbolics for a three-site radial cubic term.
   The common phase rotation is checked by a rational orthogonal matrix. *)
m = 1/2; d0 = 2/25; d1 = 17/100;
amp = {1/5, -2/5, 1/5}; phase = {3/10, 1/10, -1/5};
delta = d1 IdentityMatrix[3] + (d0 - d1) ConstantArray[1/3, {3, 3}];
potential[sigma_, pi_] := With[{chi = sigma^2 + pi^2 - m^2},
  -Dot[chi^2, delta, chi]/(16 m^4)];
action[r_, t_] := potential[r + t amp, t phase];
h = Expand[D[action[r,t], {t,2}] /. t -> 0];
h0 = h /. r -> m;
slope = D[h,r] /. r -> m;
phaseOnly = D[potential[ConstantArray[r,3], t phase], {t,2}, r] /. {t -> 0, r -> m};
rotated = potential[(3 (r+t amp) - 4 t phase)/5, (4 (r+t amp)+3 t phase)/5];
rotationCheck = Expand[rotated - action[r,t]] === 0;
If[h0 =!= 0 || phaseOnly =!= 0 || slope =!= -126/625 || !rotationCheck, Exit[1]];
Print["Hessian contribution at the reference = ", h0];
Print["Amplitude directional derivative = ", N[slope,12]];
Print["Phase-only derivative = ", phaseOnly, ", rotation check = ", rotationCheck];

(* Integrate the full spectral masses in dimensionless log variables.
   Integrate the tail directly: small propagator weights at fixed
   momentum do not imply a small contribution to the total measure. *)
density[u_?NumericQ, channel_] := Module[{ell, e, beta, re0, re, im},
  ell = (u/(1-u))^2; e = If[ell > 120, 0, Exp[-ell]];
  beta = Sqrt[1-e]; re0 = (-2 + beta (ell+2 Log[1+beta]))/(8 Pi^2);
  re = If[channel == 1, 1/50-e/20-beta^2 re0, 1/50-re0];
  im = If[channel == 1, beta^3, beta]/(8 Pi);
  2 u im/((1-u)^3 Pi (re^2+im^2))];
sa = NIntegrate[density[u, 1], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
sp = 50 + NIntegrate[density[u, 2], {u, 0, 1/2, 4/5, 1}, WorkingPrecision -> 30];
coefficient = -m (sa + sp)/(32 Pi^4);
Print["Amplitude and phase total spectral weight = ", N[sa + sp,14]];
Print["After cubic matching, L^2 log L coefficient = ", N[coefficient,14]];
If[Abs[coefficient + .027759485422] > 10^-10, Exit[1]];
