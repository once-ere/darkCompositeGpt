(* Compute four determinant logarithms and their derivatives directly
   using cubic multiplicities, rather than precombined fractions. *)
cut = 14;
counts = CoefficientList[Expand[(1 + 2 Sum[x^(k^2), {k, 1, cut}])^3], x];
q = N[2 Pi, 32];
j0 = N[4/5, 32];
m2 = N[49/100, 32];
aa = N[25/4, 32];
cv = {1, -3, 3, -1};
term[l_, n_, r_] := Module[{p, x, y, d1, d2},
 p = q n + j0;
 x = m2 + (p/l)^2 + q^2 r;
 y = Table[x + k aa, {k, 0, 3}];
 d1 = 2 p/l^2;
 d2 = 2/l^2;
 2 {cv.Log[y], d1 (cv.(1/y)), d2 (cv.(1/y)) - d1^2 (cv.(1/y^2))}
];
vals[l_] := Sum[counts[[r+1]] term[l,n,r], {n,-cut,cut}, {r,0,Length[counts]-1}];
a = vals[1];
b = vals[2];
w = 1/(1 + Exp[b[[1]]-a[[1]]]);
cov = w (1-w) (a[[2]]-b[[2]])^2;
screen = -w a[[3]] - (1-w)b[[3]] - cov;
s[l_] := (7/10)/(m2 + ((3/5+j0)/l)^2 + 29/100);
sp[l_] := -(14/10)(3/5+j0)/(l^2 (m2 + ((3/5+j0)/l)^2 + 29/100)^2);
termG = w (1-w) (s[1]-s[2]) (a[[2]]-b[[2]]);
Print["P(lapse=1), screening, score variance: ", N[{w,screen,cov},15]];
Print["Scalar derivative and score term: ", N[{w sp[1]+(1-w)sp[2]+termG,termG},15]];
