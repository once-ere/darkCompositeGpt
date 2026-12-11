(* DS-B93. Shift the symmetrically routed Euclidean frequency-energy pair.
   The rotational radial average discards the difference of squares and
   odd powers, leaving the prescribed Feynman-parameter numerator. *)
beta=u(1-u);
loop=-((-I(w0+nu/2))(-I(w0-nu/2))+
 (x0+d/2)(x0-d/2)+gap^2);
shifted=Expand[loop/.{w0->k0-(u-1/2)nu,x0->k1-(u-1/2)d}];
If[Expand[(shifted/.{k0->0,k1->0})-(beta (d^2-nu^2)-gap^2)]=!=0,Exit[1]];
(* Check the closed form using a high-precision parameter integral and
   the threshold Jacobian using the two simple delta-function roots. *)
closed[z_] := If[z==0,2/3,
 (1-ArcSinh[Sqrt[z]]/(Sqrt[z] Sqrt[1+z]))/z];
param[z_] := NIntegrate[(1-v^2)/(1+z(1-v^2)),{v,0,1},
 WorkingPrecision->35,AccuracyGoal->23];
Do[If[Abs[closed[z]-param[z]]>10^-21,Exit[2]],{z,{0,1/100,1,4,9,16}}];
density[w_,a_] := NIntegrate[w^2 x^2 closed[a^2+w^2 x^2],
 {x,0,1},WorkingPrecision->32,AccuracyGoal->19];
transverse[w_,a_] := NIntegrate[3 a^2(1-x^2) closed[a^2+w^2 x^2]/2,
 {x,0,1},WorkingPrecision->32,AccuracyGoal->19];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-B93 w,alpha,closed_density,closed_transverse"];
Do[csv[{w,a,density[w,a],transverse[w,a]}],
 {w,{1/5,1,2,4}},{a,{0,1/2,1,2}}];
(* For unit gap in z=omega/(2 gap), the root has x(1-x)=1/(4 s).
   After the substitution of the Fermi-surface angle, the threshold
   slope is the integral of Sin[theta]^2 times Pi/(2 w). *)
slope=Integrate[Pi Sin[theta]^2/(2 w),{theta,0,Pi/2}];
If[FullSimplify[slope-Pi^2/(8 w),w>0]=!=0,Exit[3]];
spectrum[w_,z_] := If[z<=1,0,Module[{excess=z^2-1,endpoint},
 endpoint=ArcSin[Min[1,w/Sqrt[excess]]];
 Pi excess/(2 w) NIntegrate[Sin[theta]^2/(1+excess Cos[theta]^2)^(3/2),
 {theta,0,endpoint},WorkingPrecision->35,AccuracyGoal->22]]];
Print["DS-B93 z,spectrum_w_0_5,spectrum_w_1,spectrum_w_2"];
Do[csv[{z,spectrum[1/2,z],spectrum[1,z],spectrum[2,z]}],
 {z,{19/20,1,1001/1000,101/100,11/10,6/5,7/5,2,3}}];
Exit[0];
