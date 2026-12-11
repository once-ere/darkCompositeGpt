(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/mixed_pair_off_shell.wl
   Compare stdout with results/mixed_pair_off_shell_wolfram.txt. *)
(* Independent wide-shell screening and fixed-interaction stationary identity. *)
(* Integrate the angular expression obtained after the wide-shell
   dispersion integral. The zero-angle case uses the continuous limit of
   the inverse-hyperbolic-sine quotient. *)
f[x_] := 1-NIntegrate[If[y==0,1,ArcSinh[x y/2]/(x y/2 Sqrt[1+(x y/2)^2])],
  {y,0,1},WorkingPrecision->30];
If[Abs[f[1]-0.049760394883]>10^-10,Exit[1]];
If[Abs[f[20]-0.793170256426]>10^-10,Exit[1]];
Print["DS-B44 wide_shell_f1=",N[f[1],15]," wide_shell_f20=",N[f[20],15]];
energy=Sqrt[radial^2+gap^2];
(* Use the stationary energy relation for a prescribed interaction to test
   equality of the two reduced energy forms. *)
difference=FullSimplify[gap^2/(2energy)-(energy-radial)+(energy-radial)^2/(2energy),
  radial>=0 && gap>0];
If[difference=!=0,Exit[1]];
Print["DS-B45 stationary grand-potential integrand is negative square divided by 2E: PASS"];
