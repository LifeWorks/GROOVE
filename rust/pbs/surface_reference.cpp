// Independent numerical probes of the production serial object file.
#include "reactions/implicitlipid/implicitlipid_reactions.hpp"
#include <iomanip>
#include <iostream>

int main() {
    std::cout << std::setprecision(17);
    for (const double d : {0.5, 12.0 + 2.0 / 3.0, 50.0}) {
        for (const double rate : {0., 0.01, 173.59, 1e6}) {
            for (const double z : {0., 1., 1.002, 2., 5., 9.}) {
                paramsIL p{};
                p.sigma = 1.;
                p.dt = 0.2;
                p.Dtot = d;
                p.ka = 2. * rate;
                p.kb = 2090.;
                p.compartmentR = 10.;
                p.compartSiteRho = 0.0125;
                double release = rate == 0. ? 0. : dissociate3D(p.dt, d, p.sigma, p.ka, p.kb);
                std::cout << d << ' ' << rate << ' ' << z << ' '
                          << pimplicitlipid_3D(z, p) << ' ' << release << ' '
                          << prob_entering_compartment(z,p) << ' '
                          << prob_exiting_compartment(z,p) << '\n';
            }
        }
    }
}
