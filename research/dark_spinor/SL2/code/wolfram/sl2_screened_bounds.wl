(* DS-B99h. Independently evaluate the analytic estimates for d=0.01.
   Construct the radial and Gaussian moments from their defining integrals. *)
d = 1/100; gap = 3/100; m = 3; r = 3/2; g2 = 4/25; offset = 9/100;
inside = (4-r^2)/(2 m);
radial[n_] := Integrate[x^n Exp[-x^2], {x,0, Infinity}];
(* The standard bound for the tail with n=0 follows by replacing
   x/r >= 1 under the Gaussian integral. Integrate by parts for n=2,4. *)
tail[0] = Exp[-r^2]/(2 r);
tail[n_] := r^(n-1) Exp[-r^2]/2 + (n-1) tail[n-2]/2;
b0 = (radial[2]/inside + tail[2]/gap)/(4 Pi^2);
bt = (radial[4]/inside + tail[4]/gap)/(12 Pi^2 m^2);
gaussian = Integrate[Exp[-x^2], {x,-Infinity,Infinity}];
absMoment = Integrate[Abs[x] Exp[-x^2], {x,-Infinity,Infinity}];
secondMoment = 2 radial[2];
l1 = 2 d absMoment gaussian^3/(2 Pi)^4;
sup = (2 d x Exp[-x^2]) /. x -> 1/Sqrt[2];
jt = 2 d secondMoment gaussian^3/(m (2 Pi)^4);
contact = 2 d (2 gaussian + 4 secondMoment) gaussian^3/((2 Pi)^4 gap);
c0 = 4 d b0/gap + 2 (2 + sup) l1/gap^2 + contact;
ct = 4 d bt/gap + 2 (2 jt + sup l1)/gap^2 + contact + 2 d b0/m;
aux = 1 - (7/10) g2 ct;
values = N[{c0,ct,offset-g2 c0,aux,offset-g2 ct/aux},16];
If[!TrueQ[values[[1]] < 1/2 && values[[2]] < 14/100 &&
   values[[3]] > 1/100 && values[[4]] > 98/100 && values[[5]] > 68/1000],Exit[1]];
Print["Density and transverse bounds, then three inverse bounds: ", values];
