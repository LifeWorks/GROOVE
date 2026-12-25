// Isolated C++ comparison only. Coordinate identical requests on a single PBS host.
#define GROOVE_DEMAND
#include <cstdio>
#include <cstdlib>
#include <fcntl.h>
#include <sys/file.h>
#include <unistd.h>

static double demand(const gsl_matrix* table, int i, double bindRadius, double Dtot, double dt)
{
    const double k = sample_rates.at(table).first;
    const double r = gsl_matrix_get(table, 0, i);
    if (k != 250000. || bindRadius != 2. || Dtot != 4. || dt != 0.1)
        throw std::runtime_error("unexpected integration parameters");
    const std::string prefix = std::string(std::getenv("GROOVE_CACHE")) + "/" + std::to_string(i);
    const std::string file = prefix + ".tsv";
    std::ofstream trace("demand.tsv", std::ios::app);
    trace << std::setprecision(17) << k << '\t' << i << '\t' << r << std::endl;
    const int lock = open((prefix + ".lock").c_str(), O_CREAT | O_RDWR, 0600);
    if (lock < 0 || flock(lock, LOCK_EX))
        throw std::runtime_error("lock failed");
    double value;
    std::ifstream input(file);
    if (input) {
        int j;
        double stored;
        if (!(input >> j >> stored >> value) || j != i || stored != r || !std::isfinite(value))
            throw std::runtime_error("inconsistent saved row");
    } else {
        integrate_one(table, i, bindRadius, Dtot, dt);
        value = gsl_matrix_get(table, 1, i);
        std::ofstream output(prefix + ".part");
        output << std::setprecision(17) << i << '\t' << r << '\t' << value << '\n';
        output.close();
        if (!output || std::rename((prefix + ".part").c_str(), file.c_str()))
            throw std::runtime_error("publish failed");
    }
    if (close(lock))
        throw std::runtime_error("release failed");
    return value;
}
