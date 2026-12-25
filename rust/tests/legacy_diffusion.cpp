// Motion peer for a fixed set of original class records and slab streams.
#include <mpi.h>
#include <algorithm>
#include <stdexcept>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <map>
#include <numeric>
#include <string>
#include <vector>
#include "macro.hpp"
#include "mpi/mpi_function.hpp"
#include "math/rand_gsl.hpp"

gsl_rng* r = nullptr;
using Packet = std::vector<unsigned char>;

static void require(bool ok) {
    if (!ok) throw std::runtime_error("failed slab stream operation");
}

// Read and write the same independent GSL file as the original solver.
static double resume(const Packet& input) {
    double dt;
#ifdef SLAB_RIGID
    require(input.size() == gsl_rng_size(r)+sizeof(dt)+1 && input.front() == 1);
    constexpr size_t prefix = 1;
#else
    constexpr size_t prefix = 0;
#endif
    std::memcpy(&dt, input.data()+prefix, sizeof(dt));
    auto* stream = std::tmpfile();
    require(stream);
    const auto size = gsl_rng_size(r);
    require(input.size() == size + sizeof(dt) + prefix);
    require(std::fwrite(input.data()+prefix+sizeof(dt), size, 1, stream) == 1);
    std::rewind(stream);
    require(gsl_rng_fread(stream, r) == 0);
    std::fclose(stream);
    return dt;
}

static Packet save() {
    auto* stream = std::tmpfile();
    require(stream);
    require(gsl_rng_fwrite(stream, r) == 0);
    std::rewind(stream);
    Packet result(gsl_rng_size(r));
    require(std::fread(result.data(), result.size(), 1, stream) == 1);
    std::fclose(stream);
    return result;
}

static void move_primaries(Packet& bytes, double dt, int writer) {
    auto* arrayRank = bytes.data();
    int nArrayRank = 0;
    int count;
    POP(count);
    std::vector<Molecule> molecules(count);
    std::map<int, int> local;
    for (int i = 0; i < count; ++i) {
        molecules[i].deserialize(arrayRank, nArrayRank);
        local.emplace(molecules[i].id, i);
    }
    size_t groups;
    POP(groups);
    std::vector<Complex> complexes(groups);
    for (auto& g : complexes) g.deserialize(arrayRank, nArrayRank);
    std::vector<size_t> order(groups);
    std::iota(order.begin(), order.end(), 0);
    std::sort(order.begin(), order.end(), [&](size_t a, size_t b) {
        return complexes[a].id < complexes[b].id;
    });
    auto draw = [dt](double d) { return d == 0. ? 0. : std::sqrt(2.*dt*d) * GaussV(); };
#ifdef SLAB_RIGID
    // Return only poses. The owner supplies the coefficients for each step.
    Membrane box;
    std::vector<MolTemplate> templates;
    for (const auto& m : molecules) {
        require(m.molTypeIndex >= 0 && m.linksToSurface == 0);
        if (templates.size() <= size_t(m.molTypeIndex))
            templates.resize(m.molTypeIndex+1);
    }
    auto trial = molecules;
#endif
    for (auto index : order) {
        auto& g = complexes[index];
        const double dx = draw(g.D.x);
        const double dy = draw(g.D.y);
        const double dz = draw(g.D.z);
        Vector delta(dx, dy, dz);
        // Complex::translate takes local slots. The neighbor sends name
        // every member by global ID, including both ends of the dimer.
        const auto ids = g.memberList;
        for (int& id : g.memberList) id = local.at(id);
#ifdef SLAB_RIGID
        Complex proposal = g;
        proposal.trajTrans = delta;
        proposal.trajRot.x = draw(g.Dr.x);
        proposal.trajRot.y = draw(g.Dr.y);
        proposal.trajRot.z = draw(g.Dr.z);
        proposal.propagate(trial, box, templates);
        g.comCoord = proposal.comCoord;
        for (int member : g.memberList) {
            auto& m = molecules[member];
            const auto& moved = trial[member];
            m.comCoord = moved.comCoord;
            for (size_t i = 0; i < m.interfaceList.size(); ++i)
                m.interfaceList[i].coord = moved.interfaceList[i].coord;
        }
#else
        g.translate(delta, molecules);
        g.comCoord += delta;
        g.tmpComCoord += delta;
#endif
        g.memberList = ids;
        g.ownerRank = writer;
    }
    nArrayRank = 0;
    PUSH(count);
    for (auto& m : molecules) m.serialize(arrayRank, nArrayRank);
    PUSH(groups);
    for (auto& g : complexes) g.serialize(arrayRank, nArrayRank);
}

int main(int argc, char** argv) {
    MPI_Init(&argc, &argv);
    int rank, size;
    MPI_Comm_rank(MPI_COMM_WORLD, &rank);
    MPI_Comm_size(MPI_COMM_WORLD, &size);
    require(argc == 4 && size % 2 == 0 && rank >= size/2);
    const std::string mode = argv[1];
    const int start = std::stoi(argv[2]), stop = std::stoi(argv[3]);
    const int owner = rank-size/2;
    r = gsl_rng_alloc(gsl_rng_mt19937);
    auto exchange = [&](const Packet& reply = {}) {
        std::vector<uint64_t> send(size), recv(size);
        std::vector<int> out(size), in(size), offsets(size);
        send[owner] = reply.size();
        MPI_Alltoall(send.data(), 8, MPI_BYTE, recv.data(), 8, MPI_BYTE, MPI_COMM_WORLD);
        out[owner] = send[owner];
        in[owner] = recv[owner];
        Packet packet(in[owner]);
        MPI_Alltoallv(reply.data(), out.data(), offsets.data(), MPI_BYTE,
                      packet.data(), in.data(), offsets.data(), MPI_BYTE, MPI_COMM_WORLD);
        return packet;
    };
    exchange(); // distribute starting primaries
    for (int step = start+1; step <= stop; ++step) {
        if (mode == "cpp" || (mode == "mixed" && step % 2 == 1)) {
            auto records = exchange();
            const double dt = resume(exchange());
            move_primaries(records, dt, rank);
            exchange(records);
            exchange(save());
        }
        exchange(); // redistribute primaries and update ghosts
    }
    gsl_rng_free(r);
    MPI_Finalize();
}
