// Probe the original serial scalar functions, independent of the Rust solver.
#include <cmath>
#include <iomanip>
#include <iostream>

double passocF(double, double, double, double, double, double);
double pirr_pfree_ratio_psF(double, double, double, double, double, double, double, double);

int main() {
    std::cout << std::setprecision(17);
    const double cases[][4] = {
        // diffusion, step, radius, intrinsic rate
        {40., .1, 2., 988.19}, {1., .25, 1., 0.}, {1., .25, 1., 4.*M_PI},
        {0.25, 1e-4, 4., .25}, {2., 1., .5, 2000.}, {1., 100., .25, 1.},
        {12., .001, .7, 2.}, {1., .25, 1., 1000.}
    };
    for (const auto& c : cases) {
        const double d=c[0], dt=c[1], sigma=c[2], k=c[3];
        const double kd=4.*M_PI*d*sigma;
        const double alpha=(1.+k/kd)*std::sqrt(d)/sigma;
        const double l=2.*std::sqrt(d*dt);
        for (double u : {0., 1e-6, .1, .9, 1., 2., 3.5}) {
            const double r0=sigma+u*l;
            const double p=passocF(r0,dt,d,sigma,alpha,k/(k+kd));
            for (double v : {0., .25, 1.5, 4.}) {
                const double r=sigma+v*l;
                const double ratio=pirr_pfree_ratio_psF(r,r0,dt,d,sigma,alpha,1.-p,1e-10);
                if (!std::isfinite(p) || !std::isfinite(ratio)) return 1;
                std::cout<<d<<' '<<dt<<' '<<sigma<<' '<<k<<' '<<r0<<' '<<r<<' '<<p<<' '<<ratio<<'\n';
            }
        }
    }
}
