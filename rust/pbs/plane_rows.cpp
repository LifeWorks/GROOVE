// Reference-only PBS driver. Every radius uses the archived GSL integrator.
#include "reactions/bimolecular/2D_reaction_table_functions.hpp"
#include <cmath>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <omp.h>

int main(int argc, char** argv)
{
    if (argc != 2) return 2;
    const std::string mode(argv[1]);
    const double rate = (mode == "988" ? 988.19 : std::stod(mode)) / 4.;
    const double radius = 2., diffusion = 4., dt = 0.1;
    // Use the exact radii and key recorded during the stock moderate-rate run.
    const double limit = std::stod("0x1.9b570f5ff3fedp+2");
    const double step = std::stod("0x1.9e7c6e43390b7p-7");
    std::vector<double> grid;
    double r, control;
    while (std::cin >> r >> control) grid.push_back(r);
    if (grid.size() != 352) return 3;
    double next = radius;
    for (double x : grid) {
        if (x != next) return 4;
        next += step;
    }
    if (next <= limit + step || grid.back() > limit + step) return 5;
    std::vector<double> values(grid.size());
    std::vector<int> done(grid.size(), 0);
    std::ifstream prior("progress.tsv");
    size_t index;
    double value, seconds;
    while (prior >> index >> r >> value >> seconds) {
        if (index >= grid.size() || done[index] || grid[index] != r || !std::isfinite(value)) return 6;
        values[index] = value;
        done[index] = 1;
    }
    std::ofstream progress("progress.tsv", std::ios::app);
    progress << std::setprecision(17);
    std::cout << "Computing " << grid.size() << " radii at k=" << rate << std::endl;
    gsl_set_error_handler_off();
    #pragma omp parallel
    {
        auto w = gsl_integration_workspace_alloc(1000000);
        IntegrandParams params;
        params.a = radius;
        params.D = diffusion;
        params.k = rate;
        params.t = dt;
        gsl_function f;
        f.function = &survival_function;
        f.params = &params;
        char id[] = "tblsur";
        #pragma omp for schedule(dynamic,1)
        for (int i = 0; i < int(grid.size()); ++i) {
            if (done[i]) continue;
            params.r0 = grid[i];
            const double begin = omp_get_wtime();
            values[i] = integrator(f, params, w, grid[i], radius, diffusion, rate, dt, id, survival_function);
            const double elapsed = omp_get_wtime() - begin;
            #pragma omp critical
            {
                progress << i << '\t' << grid[i] << '\t' << values[i] << '\t' << elapsed << std::endl;
            }
        }
        gsl_integration_workspace_free(w);
    }
    std::ostringstream name;
    name << "rows" << std::hexfloat;
    for (double k : {radius, diffusion, rate, limit, step, dt}) name << "_" << k;
    std::ofstream out(name.str() + ".tsv");
    out << std::setprecision(17);
    for (size_t i = 0; i < grid.size(); ++i) {
        if (!std::isfinite(values[i])) return 7;
        out << grid[i] << '\t' << values[i] << '\n';
    }
    out.close();
    return out && progress ? 0 : 8;
}
