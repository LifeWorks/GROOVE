// Compare population-dependent planar capture with the serial GSL integral.
#include "reactions/implicitlipid/implicitlipid_reactions.hpp"
#include <iomanip>
#include <iostream>
int main() {
    std::cout << std::setprecision(17);
    for (const double d : {0.99, 1.0}) {
        for (const double k : {1.6693, 1.678161968394973, 20.0}) {
            for (const double off : {0., 1.01, 1e6}) {
                paramsIL p{};
                p.sigma = 1.;
                p.dt = 0.1;
                p.Dtot = d;
                p.ka = k;
                p.kb = off;
                p.Na = 200;
                p.Nlipid = 3754;
                p.area = 470.*470.;
                double escape = dissociate2D(p);
                double area = pimplicitlipid_2D(p);
                std::cout << d << ' ' << k << ' ' << off << ' ' << escape << ' ' << area << std::endl;
            }
        }
    }
}
