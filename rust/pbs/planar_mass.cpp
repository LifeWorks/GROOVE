// Independent survival check. Integrate the original unbound Green function
// over the exterior of the disk and compare its complement with the flux.
#include "reactions/bimolecular/2D_reaction_table_functions.hpp"
#include <cmath>
#include <iomanip>
#include <iostream>

int main() {
    gsl_set_error_handler_off();
    auto *w = gsl_integration_workspace_alloc(10000);
    std::cout << std::setprecision(17);
    for (auto p : {IntegrandParams(2., 4., 100., 0.1),
                   IntegrandParams(1., 1., 1., 1.),
                   IntegrandParams(3., 2., 10., 0.02)}) {
        const double scale = std::sqrt(p.D * p.t);
        for (int i : {0, 1, 10, 50, 100, 150, 250, 349}) {
            p.r0 = p.a + i * scale / 50;
            std::cout << p.a << ' ' << i;
            gsl_function f = {pir_function, &p};
            for (int steps : {256, 512, 1024}) {
                double dr = (p.r0 - p.a + 14 * scale) / steps;
                double mass = 0;
                for (int j = 0; j <= steps; ++j) {
                    p.r = p.a + dr * j;
                    double value, error;
                    auto status = gsl_integration_qag(&f, 0, 9 / scale, 1e-13, 1e-11,
                                                     10000, 6, w, &value, &error);
                    if (status && error > 1e-11) return 1;
                    double weight = (j == 0 || j == steps) ? 1 : (j % 2 ? 4 : 2);
                    mass += weight * 2 * M_PI * p.r * value;
                }
                std::cout << ' ' << 1 - mass * dr / 3;
            }
            std::cout << std::endl;
        }
    }
    gsl_integration_workspace_free(w);
}
