(* Independent moments of the spacelike-conditioned coframe reference. *)
law = BetaDistribution[3/2,1/2];
F[q_] := PDF[law,q];
p = FullSimplify[Integrate[F[q],{q,0,1/2}]];
e[f_] := FullSimplify[Integrate[F[q] f,{q,0,1/2}]/p];
(* B has squared spatial volume 1-q, and wedge² Q has spatial
   projected covariance trace 3-2 q. Four-column Gaussian QR gives
   the stated independent chi degrees for the volume. *)
a = e[12 (3-2 q)]; b = e[24 q+16 (3-q)]; d = 2 a;
singleMean = Moment[GammaDistribution[2,1],1];
singleSecond = Moment[GammaDistribution[2,1],2];
faceSecond = 3 (4 singleSecond/3)^4/4;
curvature = (2 faceSecond-2 singleMean^6 singleSecond)a/3+
             2 faceSecond b/9+singleMean^6 singleSecond d/3;
lapse = ChiDistribution[4];
chs = ChiDistribution /@ {4,3,2};
volMean = Mean[lapse] (Times@@(Mean /@ chs)) e[Sqrt[1-q]];
volSecond = Moment[lapse,2] (Times@@(Moment[#,2]& /@ chs)) e[1-q];
varVol = volSecond-volMean^2;
Print["Probability, mean q: ", N[{p,e[q]},16]];
Print["A, B0, D: ", N[{a,b,d},16]];
Print["Curvature variance: ", N[curvature,16]];
Print["Volume mean and variance: ", N[{volMean,varVol},16]];
Print["Phase modulus at kappa_bar=32 and z=0: ",N[Exp[-curvature/(8 32^2)],16]];
