// Independent survival check. Integrate the original unbound Green function
// over the exterior of the disk and compare its complement with the flux.
#include "reactions/bimolecular/2D_reaction_table_functions.hpp"
#include <cmath>
#include <iomanip>
#include <iostream>
#include <string>
#include <vector>

int main(int argc, char **argv) {
    const bool grid = argc == 3 && std::string(argv[1]) == "--grid";
    const bool rates = grid || (argc == 2 && std::string(argv[1]) == "--rates");
    if (!rates && argc != 1) return 2;
    gsl_set_error_handler_off();
    auto *w = gsl_integration_workspace_alloc(10000);
    std::cout << std::setprecision(17);
    std::vector<IntegrandParams> cases = {
        {2., 4., 100., 0.1}, {1., 1., 1., 1.}, {3., 2., 10., 0.02}};
    if (rates) {
        cases = {{2., 4., 988.19 / 4, 0.1}, {2., 4., 250000., 0.1}, {2., 4., 2500000., 0.1}};
        if (grid) {
            const std::string group(argv[2]);
            if (group != "988" && group != "1000000" && group != "10000000") return 2;
            const auto selected = cases[group == "988" ? 0 : (group == "1000000" ? 1 : 2)];
            cases = {selected};
        }
    }
    for (auto p : cases) {
        const double scale = std::sqrt(p.D * p.t);
        std::vector<int> indices = {0, 1, 10, 50, 100, 150, 250, 349};
        if (grid) {
            indices.clear();
            for (int i = 0; i < 352; ++i) indices.push_back(i);
        } else if (rates) {
            // Moderate-rate outliers, surrounding radii, and negative tail.
            indices = {0, 164, 165, 166, 209, 210, 211, 214, 215, 216, 274, 275,
                       285, 286, 289, 290, 291, 337, 344, 351};
            if (p.k == 250000.) indices = {0, 133, 134, 240, 241, 269, 351};
            if (p.k == 2500000.) indices = {0, 22, 80, 122, 135, 240, 351};
        }
        for (int i : indices) {
            p.r0 = p.a + i * scale / 50;
            std::cout << (rates ? p.k : p.a) << ' ' << i;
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
