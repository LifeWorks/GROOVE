#include "math/Faddeeva.hpp"
#include "tracing.hpp"

double pirr_pfree_ratio_psF_1D(
    double rCurr, double r0, double tCurr, double Dtot, double bindrad, double ka, double ps_prev)
{
    if (bindrad == 0.0){
        // With b = ka sqrt(t/D) as in passocF_1D, the full-line sink
        // strength is 2 ka. The image term in the signed propagator is
        // ka/(2D) exp(-s²) erfcx(s+b), s = (|x|+x0)/sqrt(4Dt).
        // Cancel the common free Gaussian before dividing to avoid 0/0.
        const double length = sqrt(4.0 * Dtot * tCurr);
        const double s = (rCurr + r0) / length;
        const double z = 4.0 * (rCurr / length) * (r0 / length);
        const double b = ka * sqrt(tCurr / Dtot);
        const double u = s + b;
        const double e = Faddeeva::erfcx(u);
        // Evaluate 1 - sqrt(pi) b erfcx(u) without subtracting nearly
        // equal values at large rates and small separations.
        double residual = 1.0 - sqrt(M_PI) * b * e;
        if (u > 32.0) {
            const double q = 0.5 / (u * u);
            const double h = q * (1.0 - 3*q*(1.0 - 5*q*(1.0 - 7*q*(1.0 - 9*q*(1.0 - 11*q)))));
            residual = h + sqrt(M_PI) * s * e;
        }
        return (-expm1(-z) + exp(-z) * residual) / ps_prev;
    } else {
        /*
        This follows the solution of "radiation boundary condition"
        The PDE should be rewritten as:
            dp/dt = D d2p/dx2
        with initial condition 
            p(x,0) = delta(x - r0)
        and boundary condition at x = bindrad
            D dp/dx |(x=bindrad) = ka p(bindrad, t)
        */
        // combined variables
        const double fDt = 4.0 * Dtot * tCurr;
        const double sq_fDt = sqrt(fDt);
        const double sq_pifDt = sqrt(4.0 * M_PI * Dtot * tCurr);
        const double dx_m = rCurr - r0;
        const double dx_p = rCurr + r0;
        const double dx_sigma = rCurr + r0 - 2.0 * bindrad;
        const double x_sigma_m = r0 - bindrad;
        const double x_sigma_p = r0 + bindrad;
        const double sq_scale_t{ka * sqrt(tCurr / Dtot)};

        // normalized p_free
        double ep1 = exp(-dx_m * dx_m / fDt);
        double ep2 = exp(-dx_p * dx_p / fDt);
        double I_free = sqrt(M_PI * Dtot * tCurr) *
                (erf(x_sigma_m / sq_fDt) + erf(x_sigma_p / sq_fDt));
        double p_free_norm = (ep1 - ep2) / I_free;

        // p_irr
        double ep3 = exp(-dx_sigma * dx_sigma / fDt);
        double sep = dx_sigma / sq_fDt + sq_scale_t;
        double p_irr = (ep1 + ep3) / sq_pifDt - ka / Dtot * ep3 * Faddeeva::erfcx(sep);

        // reweighting ratio
        double ratio = p_irr / ps_prev / p_free_norm;

        return ratio;
    }
    
}
