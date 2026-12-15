// Reference stream for the binomial sampler on either side of the switch.
#include <gsl/gsl_randist.h>
#include <iomanip>
#include <iostream>
int main() {
    auto rng = gsl_rng_alloc(gsl_rng_mt19937);
    struct Case { unsigned n; double p; };
    const Case cases[] = {{28, .499}, {28, .5}, {40, .5}, {70, .2},
                          {100, .35}, {200, .87}, {1500, .01}, {5000, .49},
                          {100000, .125}, {1000000, .998}, {10000000, .5}};
    std::cout << std::setprecision(17);
    for (auto c : cases) {
        gsl_rng_set(rng, 123);
        std::cout << c.n << ' ' << c.p;
        for (unsigned i=0; i<64; i++)
            std::cout << ' ' << gsl_ran_binomial(rng,c.p,c.n);
        std::cout << ' ' << gsl_rng_get(rng) << '\n';
    }
    gsl_rng_free(rng);
}
