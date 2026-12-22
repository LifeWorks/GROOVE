"""Evaluate only the two requested GSL rows during a recorded C++ return.

This changes a job-local reference build. It never supplies the Rust
probability or a fitted approximation to the C++ interpolation routine.
"""
from hashlib import sha256
from pathlib import Path
import sys


def prepare(reference):
    base = reference/'src/reactions'
    create = base/'create_survMatrix.cpp'
    prev = base/'get_prevSurv.cpp'
    assert sha256(create.read_bytes()).hexdigest() == '62a00b4db6405a09cdfe0f821ae878c5458661fa0c299f39c178986d9f7c36ad'
    assert sha256(prev.read_bytes()).hexdigest() == 'b7c66f9a6d1443e47398f658d3f7b14cb2bc0fd8c7250d88c07f80387de5a365'
    head, setup = create.read_text().split('    size_t ctr { 0 };')
    init = setup[setup.index('    char funcID'):setup.index('    gsl_set_error_handler_off();')]
    calc = setup[setup.index('        intParams.r0 = RIndex;'):setup.index('        ctr = ctr + 1;')]
    init, calc = (s.replace('params.timeStep', 'dt') for s in (init, calc))
    create.write_text('''#include <chrono>
#include <cmath>
#include <fstream>
#include <iomanip>
#include <map>
#include <stdexcept>
''' + head + '''
    extern std::map<const gsl_matrix*, std::pair<double,gsl_matrix*>> sample_rates;
    if (bindRadius != 2. || Dtot != 4. || params.timeStep != 0.1 ||
        !(kr == 988.19/4. || kr == 1e6/4. || kr == 1e7/4.))
        throw std::runtime_error("unexpected plane table");
    sample_rates[survMatrix] = std::make_pair(kr,survMatrix);
    size_t i = 0;
    for (double r=bindRadius; r<=comRMax+RStepSize; r+=RStepSize)
        gsl_matrix_set(survMatrix, 0, i++, r);
    if (i != 352) throw std::runtime_error("unexpected radius grid");
}

std::map<const gsl_matrix*, std::pair<double,gsl_matrix*>> sample_rates;
static std::map<std::pair<double,double>, double> samples;

void sample_plane(const gsl_matrix* table, int index, double bindRadius, double Dtot, double dt)
{
    const double kr = sample_rates.at(table).first;
    auto survMatrix = sample_rates.at(table).second;
    std::ofstream log("sample.tsv", std::ios::app);
    log << std::setprecision(17);
    for (int ctr=index; ctr<=index+1; ++ctr) {
        const double RIndex = gsl_matrix_get(table, 0, ctr);
        auto key = std::make_pair(kr,RIndex);
        if (samples.count(key)) {
            gsl_matrix_set(survMatrix, 1, ctr, samples.at(key));
            continue;
        }
        log << "request\\t" << kr << '\\t' << ctr << '\\t' << RIndex << std::endl;
        auto start = std::chrono::steady_clock::now();
''' + init + '''
        auto handler = gsl_set_error_handler_off();
        auto w = gsl_integration_workspace_alloc(1e6);
''' + calc + '''
        gsl_integration_workspace_free(w);
        gsl_set_error_handler(handler);
        double result = gsl_matrix_get(table, 1, ctr);
        if (!std::isfinite(result)) throw std::runtime_error("invalid integral");
        samples.emplace(key,result);
        double elapsed = std::chrono::duration<double>(std::chrono::steady_clock::now()-start).count();
        log << "result\\t" << kr << '\\t' << ctr << '\\t' << RIndex << '\\t' << result << '\\t' << elapsed << std::endl;
    }
}
''')
    mark = '    double val01 = '
    prev.write_text(prev.read_text().replace(mark, '''
    extern void sample_plane(const gsl_matrix*, int, double, double, double);
    sample_plane(survMatrix, index, bindRadius, Dtot, deltaT);
''' + mark))


def compare(folder, original, grid):
    def hashes(root):
        files = {}
        for part in ('DATA', 'RESTARTS'):
            for name in sorted((root/part).rglob('*')):
                if not name.is_file():
                    continue
                body = name.read_bytes()
                if name.name.startswith('rng_state'):
                    assert len(body) == 5000
                    body = body[:4996]
                files[str(name.relative_to(root))] = sha256(body).hexdigest()
        return files
    assert hashes(folder) == hashes(original)
    rows = [tuple(map(float, line.split())) for line in grid.read_text().splitlines()]
    values = [s.split() for s in (folder/'sample.tsv').read_text().splitlines() if s.startswith('result')]
    assert values and len(rows) == 352
    for _, k, i, radius, p, t in values:
        assert float(k) == 988.19/4 and rows[int(i)] == (float(radius), float(p)) and float(t) >= 0
    assert hashes(folder)
    print('Stock match', len(hashes(folder)), 'files and', len(values), 'exact requested values')


if __name__ == '__main__':
    assert __debug__
    if len(sys.argv) == 2:
        prepare(Path(sys.argv[1]))
    else:
        compare(*map(Path, sys.argv[1:]))
