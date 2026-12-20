// Invoke the two original kernels directly, before any trajectory selection.
#include <cmath>
#include <iomanip>
#include <iostream>
double passocF_1D(double, double, double, double, double);
double pirr_pfree_ratio_psF_1D(double, double, double, double, double, double, double);

int main() {
    std::cout << std::setprecision(17)
              << "D\tdt\tradius\tka\tbefore\tnow\tp0\tp1\tratio\n";
    for (double diffusion : {0.1, 1., 40.})
        for (double dt : {0.01, 0.1})
            for (double radius : {0., 2.})
                for (double rate : {0.001, 0.5, 4., 30.})
                    for (double gap : {0., 0.25, 1., 3.}) {
                        const double length = std::sqrt(4.*diffusion*dt);
                        const double a = radius + gap * length;
                        const double b = radius + (gap+0.125) * length;
                        const double p = passocF_1D(a,dt,diffusion,radius,rate);
                        const double q = passocF_1D(b,dt,diffusion,radius,rate);
                        const double ratio = pirr_pfree_ratio_psF_1D(b,a,dt,diffusion,radius,rate,1.-p);
                        std::cout << diffusion << '\t' << dt << '\t' << radius << '\t' << rate << '\t'
                                  << a << '\t' << b << '\t' << p << '\t' << q << '\t' << ratio << '\n';
                    }
}
