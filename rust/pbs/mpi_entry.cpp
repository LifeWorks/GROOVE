// Command-line observation only. Use the original parser and the same
// Parameters initialization as EXEs/nerdss_mpi.cpp, before input dispatch.
#include <fstream>
#include <mpi.h>
#include "src/parser/parse_command.cpp"

int main(int argc, char** argv) {
    MPI_Init(&argc, &argv);
    int rank;
    MPI_Comm_rank(MPI_COMM_WORLD, &rank);
    Parameters params{};
    unsigned seed = 123;
    std::string model, restart, addition, coordinates;
    parse_command(argc, argv, params, model, restart, addition, coordinates, seed);
    std::ofstream out("parsed-" + std::to_string(rank) + ".tsv");
    out << rank << '\t' << params.rank << '\t' << restart << '\t'
        << coordinates << '\n';
    out.close();
    MPI_Finalize();
    return out ? 0 : 1;
}
