// Replaces the sampling function in the isolated 9hb diagnostic.
#include <cstdlib>

void sample_plane(const gsl_matrix* table, int index, double bindRadius, double Dtot, double dt)
{
    const auto entry = sample_rates.at(table);
    const double k = entry.first;
    static std::map<std::pair<double, int>, std::pair<double, double>> rows;
    if (rows.empty()) {
        std::ifstream stream(std::getenv("GROOVE_ROWS"));
        int row;
        double rate, r, p;
        while (stream >> rate >> row >> r >> p) {
            if (!rows.emplace(std::make_pair(rate, row), std::make_pair(r, p)).second)
                throw std::runtime_error("duplicate reference radius");
        }
        if (!stream.eof() || rows.size() < 708)
            throw std::runtime_error("incomplete reference grids");
    }
    std::ofstream log("requests.tsv", std::ios::app);
    bool missing = false;
    for (int i = index; i <= index + 1; ++i) {
        const double radius = gsl_matrix_get(table, 0, i);
#ifdef GROOVE_DEMAND
        if (!rows.count({k, i})) {
            const double p = demand(table, i, bindRadius, Dtot, dt);
            rows.emplace(std::make_pair(k, i), std::make_pair(radius, p));
        }
#endif
        const auto value = rows.find(std::make_pair(k, i));
        log << std::setprecision(17) << k << '\t' << i << '\t' << radius << '\t';
        if (value == rows.end()) {
            log << "missing" << std::endl;
            missing = true;
            continue;
        }
        if (value->second.first != radius)
            throw std::runtime_error("inconsistent reference grid");
        const double p = value->second.second;
        gsl_matrix_set(entry.second, 1, i, p);
        log << p << std::endl;
    }
    if (missing)
        std::exit(75);
}
