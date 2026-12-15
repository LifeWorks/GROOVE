"""Reproduce the two cancellation-sensitive constants in tests/pair.rs."""
from decimal import Decimal as D, getcontext
from pathlib import Path

getcontext().prec = 70
PI = D("3.141592653589793238462643383279502884197169399375105820974944592307816")


def tail(x):
    # h(x) = 1 - sqrt(pi) x erfcx(x). At x > 450 the next term
    # after this alternating asymptotic expansion is below 1e-78.
    assert x > 450
    term = D(1)
    result = D(0)
    for i in range(1, 18):
        term *= -(2 * i - 1) / (2 * x * x)
        result -= term
    return result


def erf(x):
    assert 0 <= x < 1
    term = result = x
    for i in range(1, 50):
        term *= -x * x / i
        result += term / (2 * i + 1)
    return 2 * result / PI.sqrt()


def reference(r0, p):
    # D=2, dt=1, radius=current=0.5, k=2000. Match the exact
    # binary64 inputs, including the survival implied by the C++ output.
    length = 2 * D(2).sqrt()
    b = (1 + 500 / PI) * length
    z = D("0.5") / length
    u = D(r0) / length
    x = u - z
    norm = 1 + ((-x*x).exp() - (-(u+z)**2).exp()) / (2 * PI.sqrt() * u)
    norm += (erf(x) - erf(u+z)) / 2
    h = tail(x+b)
    return 2 * (h + x * (1-h) / (x+b)) * norm / (1 - (-4*u*z).exp()) / (1 - D(p))


if __name__ == "__main__":
    table = Path(__file__).resolve().parents[1] / "tests/fixtures/pair/cpp-kernels.txt"
    results = []
    for row in table.read_text().splitlines():
        d, dt, s, k, r0, r, p, ratio = map(float, row.split())
        if (d, dt, s, k, r) == (2, 1, 0.5, 2000, 0.5) and r0 < 0.50001:
            results.append(reference(r0, p))
            print(r0, results[-1], "C++ relative error", abs(D(ratio)/results[-1] - 1))
    assert len(results) == 2
