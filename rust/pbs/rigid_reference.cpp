// A deterministic probe of the production C++ rigid-body functions.
// Link against the objects from the serial reference build, excluding main.
#include "classes/class_Molecule_Complex.hpp"
#include "math/rand_gsl.hpp"
#include <iomanip>
#include <iostream>

gsl_rng *r = nullptr;
long long randNum = 0;
unsigned long totMatches = 0;

static void emit(const Coord &v) {
    std::cout << std::setprecision(17) << v.x << ' ' << v.y << ' ' << v.z << '\n';
}

int main() {
    std::vector<MolTemplate> types(2);
    types[0].D = Coord(2, 0, 6);
    types[1].D = Coord(2, 1, 3);
    types[0].Dr = Coord(8, 8, 0);
    types[1].Dr = Coord(8, 1, 8);
    std::vector<Molecule> particles(2);
    particles[0].mass = 1;
    particles[1].mass = 3;
    particles[0].comCoord = Coord(-3, 2, 0);
    particles[1].comCoord = Coord(1, 2, 4);
    for (int i = 0; i < 2; ++i) {
        particles[i].molTypeIndex = i;
        particles[i].interfaceList.resize(1);
        particles[i].interfaceList[0].coord = particles[i].comCoord + Coord(0, 0.25, 0);
    }
    Complex body{};
    body.memberList = {0, 1};
    body.update_properties(particles, types);
    emit(body.comCoord);
    emit(body.D);
    emit(body.Dr);
    body.trajTrans = Vector(1, -2, 0.5);
    body.trajRot = Coord(0.1, 0.2, -0.3);
    body.propagate(particles, Membrane{}, types);
    for (const auto &p : particles) {
        emit(p.comCoord);
        emit(p.interfaceList[0].coord);
    }
    types[0].D = Coord(1e-51, 2, 2);
    types[0].Dr = Coord(1e-51, 2, 2);
    body.update_properties(particles, types);
    emit(body.D);
    emit(body.Dr);
}
