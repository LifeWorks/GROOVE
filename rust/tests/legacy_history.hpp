// Exercise the production conversions for the partial dimer in the original
// four-message peer test. The third molecule is a local encounter partner.
// Its slot and global ID are intentionally different.
#pragma once
#include <cassert>
#include <fstream>

static void check_local_history(std::vector<Molecule>& sent, const Complex& pair, int rank) {
    int size;
    MPI_Comm_size(MPI_COMM_WORLD, &size);
    MpiContext context(size, 1024);
    context.rank = rank;
    auto local = sent;
    local.resize(4);
    local[2].id = 3;
    local[3].id = 2;
    std::vector<Complex> groups(2);
    groups[1] = pair;
    assert(pair.id == 0);
    std::vector<int> changed{0, 1};
    for (int i : changed) {
        auto& m = local[i];
        m.index = i;
        m.myComIndex = 1;
        assert((m.id == 0 || m.id == 203) && m.id != local[1-i].id);
        for (auto& site : m.interfaceList) {
            if (site.interaction.partnerId == local[1-i].id)
                site.interaction.partnerIndex = 1-i;
        }
    }

    // Choose one local encounter. Only the two dimer records are returned
    // to the Rust rank. It checks the entire serialized response.
    auto set_history = [](Molecule& m) {
        m.prevlist = {2};
        m.prevmyface = {0};
        m.prevpface = {0};
        m.prevnorm = {1.25};
        m.ps_prev = {0.75};
        m.prevsep = {2.5};
    };
    auto valid = [](const Molecule& m) {
        assert(m.prevmyface == std::vector<int>{0} && m.prevpface == std::vector<int>{0});
        assert(m.prevnorm == std::vector<double>{1.25} && m.ps_prev == std::vector<double>{0.75});
        assert(m.prevsep == std::vector<double>{2.5});
        return m.prevlist == std::vector<int>{2};
    };
    auto& m = local[0];
    set_history(m);
    bool send[2];
    for (int i = 0; i < 2; ++i) {
        int saved = m.myComIndex;
        indices_to_IDs(m, local, groups);
        assert(m.myComIndex == pair.id);
        bool linked = false;
        for (const auto& site : m.interfaceList)
            linked |= site.interaction.partnerId == local[1].id;
        assert(linked);
        m.myComIndex = saved;
        send[i] = valid(m);
    }
    set_history(m);
    IDs_to_indices(context, local, changed);
    assert(m.bndpartner == std::vector<int>{1});
    assert(local[1].bndpartner == std::vector<int>{0});
    bool receive = valid(m);
#ifdef GROOVE_PRIOR_HISTORY
    assert(!send[0] && send[1] && !receive);
#else
    assert(send[0] && send[1] && receive);
#endif
    set_history(sent[0]);
    std::ofstream log("history-" + std::to_string(rank) + ".tsv");
    log << size << '\t' << rank << '\t' << send[0] << '\t' << send[1] << '\t' << receive << '\n';
    assert(log.good());
}
