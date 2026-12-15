// Independent reference values from the serial solver's three integrands.
#include "reactions/bimolecular/2D_reaction_table_functions.hpp"
#include <cmath>
#include <iomanip>
#include <iostream>

int main() {
    gsl_set_error_handler_off();
    auto *work = gsl_integration_workspace_alloc(1000000);
    std::cout << std::setprecision(17);
    for (auto p : {IntegrandParams(2., 4., 100., 0.1),
                   IntegrandParams(1., 1., 1., 1.),
                   IntegrandParams(3., 2., 10., 0.02)}) {
        auto scale = std::sqrt(p.D * p.t);
        for (int i : {0, 1, 10, 50, 100, 150, 250, 349}) {
            p.r0 = p.a + i * scale / 50;
            gsl_function f = {survival_function, &p};
            char name[] = "tblsur";
            double prob = integrator(f, p, work, p.r0, p.a, p.D, p.k, p.t, name, survival_function);
            double norm, err;
            f.function = norm_function;
            if (gsl_integration_qagiu(&f, p.a, 1e-10, 1e-10, 1000000, work, &norm, &err))
                return 1;
            for (int j : {0, 20, 50, 150, 349}) {
                p.r = p.a + j * scale / 50;
                f.function = pir_function;
                double density = integrator(f, p, work, p.r0, p.a, p.D, p.k, p.t, name, pir_function);
                std::cout << p.a << ' ' << p.D << ' ' << p.k << ' ' << p.t << ' '
                          << i << ' ' << j << ' ' << prob << ' ' << norm << ' ' << density << '\n';
            }
        }
        std::cout.flush();
    }
    gsl_integration_workspace_free(work);
}
