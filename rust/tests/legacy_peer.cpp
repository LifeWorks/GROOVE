// Test peer for the original C++ record methods in a mixed MPI job.
// Input comes only from the two fixed step-20 fixture messages.
#include <mpi.h>
#include <cstdint>
#include <cstring>
#include <iostream>
#include <vector>
#include "macro.hpp"
#include "mpi/mpi_function.hpp"

int Molecule::numberOfMolecules = 0;
int Complex::numberOfComplexes = 0;
int Complex::currNumberComTypes = 0;
int Complex::currNumberMolTypes = 0;
std::vector<int> Complex::obs{};

using Packet = std::vector<unsigned char>;

#ifdef GROOVE_TEST_LOCAL_HISTORY
#include "legacy_history.hpp"
#endif

// Translate whole groups and assign their new owner. The original
// serializer writes the same record layout after this change of pose.
static void translate(Packet& bytes, int owner, double dx) {
    auto* arrayRank = bytes.data();
    int nArrayRank = 0;
    int count;
    POP(count);
    std::vector<Molecule> molecules(count);
    for (auto& m : molecules) {
        m.deserialize(arrayRank, nArrayRank);
        m.comCoord.x += dx;
        for (auto& site : m.interfaceList) site.coord.x += dx;
    }
    size_t groups;
    POP(groups);
    std::vector<Complex> complexes(groups);
    for (auto& g : complexes) {
        g.deserialize(arrayRank, nArrayRank);
        g.comCoord.x += dx;
        g.tmpComCoord.x += dx;
        g.ownerRank = owner;
    }
#ifdef GROOVE_TEST_LOCAL_HISTORY
    if (count == 2 && groups == 1) check_local_history(molecules, complexes[0], owner);
#endif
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
    std::vector<uint64_t> send(size), recv(size);
    std::vector<int> out(size), in(size), offsets(size);
    Packet packet(1);
    const bool paired = argc == 2 && std::strcmp(argv[1], "paired") == 0;
    if (paired && (size % 2 || rank < size / 2 || size < 4 || size > 8)) {
        std::cerr << "expected two to four Rust ranks followed by matching C++ peers\n";
        MPI_Abort(MPI_COMM_WORLD, 1);
    }
    const int source = paired ? rank - size / 2 : 0;
    auto exchange = [&](bool reply) {
        send[source] = reply ? packet.size() : 0;
        MPI_Alltoall(send.data(), 8, MPI_BYTE, recv.data(), 8, MPI_BYTE, MPI_COMM_WORLD);
        out[source] = send[source];
        in[source] = recv[source];
        Packet incoming(std::max(1, in[source]));
        MPI_Alltoallv(packet.data(),out.data(),offsets.data(),MPI_BYTE,
                      incoming.data(),in.data(),offsets.data(),MPI_BYTE,MPI_COMM_WORLD);
        if (in[source]) packet.swap(incoming);
    };
    if (paired) {
        const int half = 2*(size/2-1);
        exchange(false); // initial distribution among the Rust ranks
        for (int step = 1; step <= 2*half; ++step) {
            exchange(false);
            translate(packet, rank, step <= half ? 2048.0 : -2048.0);
            exchange(true);
            exchange(false); // redistribution
            exchange(false); // measurement
            if (step % 2) {
                // Each split and join uses a claim and a new distribution.
                // The last exchange records the per-slab event counts.
                for (int phase = 0; phase < 5; ++phase) exchange(false);
            }
        }
    } else {
        for (int step = 1; step <= 4; ++step) {
            exchange(false);
            translate(packet, rank, rank*step*0.25);
            exchange(true);
        }
    }
    MPI_Finalize();
}
