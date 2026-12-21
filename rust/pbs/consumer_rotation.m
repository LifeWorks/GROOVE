addpath('MATLAB_functions');
angles = [-pi, -0.125, 0, pi/2, pi-1e-10];
f = fopen('vectors.txt','w');
for x = angles
  for y = angles
    for z = angles
      M = rotateEulerZ(z) * rotation_axis_angle(y,[0;1;0]) * rotateEulerX(x);
      for v = [1 0 2; 0 1 -3; 0 0 5]
        fprintf(f,'%.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n', x,y,z,v,M*v);
      end
    end
  end
end
fclose(f);
