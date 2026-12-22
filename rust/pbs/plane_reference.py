"""Run the archived survival integrals by independent radius on a PBS-local copy."""
from hashlib import sha256
from pathlib import Path
import sys

source=Path(sys.argv[1])/'src/reactions/create_survMatrix.cpp'
assert sha256(source.read_bytes()).hexdigest()=='62a00b4db6405a09cdfe0f821ae878c5458661fa0c299f39c178986d9f7c36ad'
text=source.read_text()
head,setup=text.split('    size_t ctr { 0 };')
init=setup[setup.index('    char funcID'):setup.index('    gsl_set_error_handler_off();')]
calc=setup[setup.index('        intParams.r0 = RIndex;'):setup.index('        ctr = ctr + 1;')]
# Preserve the original accumulation order for the radius grid and
# the original integrator, error criteria, integrand and matrix writes.
source.write_text('''#include <cstdlib>
#include <fstream>
#include <iomanip>
#include <sstream>
#include <vector>
#include <stdexcept>
#include <iostream>
''' + head + '''
    std::vector<double> grid;
    for (double r=bindRadius; r<=comRMax+RStepSize; r+=RStepSize) grid.push_back(r);
    std::ostringstream name;
    name << std::getenv("GROOVE_SURV_DIR") << "/rows" << std::hexfloat;
    for (auto k : {bindRadius,Dtot,kr,comRMax,RStepSize,params.timeStep}) name << "_" << k;
    name << ".tsv";
    std::ifstream prior(name.str());
    if (prior) {
        for (size_t i=0; i<grid.size(); ++i) {
            double radius, value;
            if (!(prior >> radius >> value) || radius!=grid[i])
                throw std::runtime_error("inconsistent survival table");
            gsl_matrix_set(survMatrix,0,i,radius);
            gsl_matrix_set(survMatrix,1,i,value);
        }
        std::cerr << "Reused " << grid.size() << " survival rows k=" << kr << std::endl;
        return;
    }
    std::cerr << "Computing " << grid.size() << " survival rows k=" << kr << std::endl;
    gsl_set_error_handler_off();
    #pragma omp parallel
    {
''' + init + '''
    auto w = gsl_integration_workspace_alloc(1e6);
    #pragma omp for schedule(dynamic,1)
    for (size_t ctr=0; ctr<grid.size(); ++ctr) {
        const double RIndex = grid[ctr];
''' + calc + '''
    }
    gsl_integration_workspace_free(w);
    }
    gsl_set_error_handler(nullptr);
    std::ofstream output(name.str());
    output << std::setprecision(17);
    for (size_t i=0; i<grid.size(); ++i)
        output << grid[i] << '\\t' << gsl_matrix_get(survMatrix,1,i) << '\\n';
    output.close();
    if (!output) throw std::runtime_error("cannot save survival table");
    std::cerr << "Saved " << grid.size() << " survival rows k=" << kr << std::endl;
}
''')
