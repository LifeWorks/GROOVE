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
    for (int turn=0; turn<8; ++turn) {
        send[0] = turn%2 ? packet.size() : 0;
        MPI_Alltoall(send.data(), 8, MPI_BYTE, recv.data(), 8, MPI_BYTE, MPI_COMM_WORLD);
        out[0] = send[0];
        in[0] = recv[0];
        Packet incoming(std::max(1, in[0]));
        MPI_Alltoallv(packet.data(),out.data(),offsets.data(),MPI_BYTE,
                      incoming.data(),in.data(),offsets.data(),MPI_BYTE,MPI_COMM_WORLD);
        if (turn%2==0) {
            packet.swap(incoming);
            translate(packet,rank,rank*(1+turn/2)*0.25);
        }
    }
    MPI_Finalize();
}
