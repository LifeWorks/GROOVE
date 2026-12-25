#pragma once
#include <algorithm>
#include <cstdint>
#include <fstream>
#include <set>
#include <sstream>
#include <stdexcept>
#include <vector>

// Optional RX1 data for soluble assemblies and independent point removals. Keep the
// external identity separate from the dense molecule and complex indices.
class SerialIds {
    using Id = std::uint64_t;
    struct Link { Id a, x, b, y; };
    Id next = 0;
    std::vector<Id> ids;
    std::vector<Link> pairs;
    std::vector<int> vacancies;
    bool enabled = false;
    bool independent = false;
    std::vector<std::size_t> order;

    static Id checksum(const std::string& s) {
        Id h = 0xcbf29ce484222325ULL;
        for (unsigned char c : s) h = (h ^ c) * 0x100000001b3ULL;
        return h;
    }
    static void require(bool ok) {
        if (!ok) throw std::runtime_error("Inconsistent RX1 turnover metadata");
    }
public:
    void load(const std::string& file, long long step, const std::vector<Molecule>& mol,
              bool points = false) {
        std::ifstream input(file);
        std::string line;
        while (std::getline(input, line)) {
            if (line.find("implicitLipidsParams = ") != 0) continue;
            const auto pos = line.find(" RX1 ");
            if (pos == std::string::npos) return;
            std::istringstream row(line.substr(pos + 5));
            Id hash, count, releases;
            long long saved;
            require(bool(row >> hash));
            std::string body;
            require(bool(std::getline(row, body)) && body.size() > 1 && checksum(body.substr(1)) == hash);
            std::istringstream fields(body.substr(1));
            require(bool(fields >> saved >> next >> count) && saved == step && count == mol.size());
            std::set<Id> unique;
            for (const auto& m : mol) {
                Id id;
                require(bool(fields >> id) && id < next
                        && (points ? unique.insert(id).second : ids.empty() || ids.back() < id)
                        && !m.isEmpty && m.index == static_cast<int>(ids.size()));
                ids.push_back(id);
            }
            require(bool(fields >> releases) && releases <= count / 2);
            for (Id i = 0; i < releases; ++i) {
                Link e;
                require(bool(fields >> e.a >> e.x >> e.b >> e.y) && e.a < e.b && e.b < next);
                pairs.push_back(e);
            }
            std::string extra;
            if (points) {
                require(releases == 0);
                independent = true;
                if (fields >> extra) {
                    Id n;
                    require(extra == "RO1" && bool(fields >> n) && n == count);
                    std::vector<bool> seen(count);
                    for (Id i = 0; i < n; ++i) {
                        std::size_t slot;
                        require(bool(fields >> slot) && slot < count && !seen[slot]);
                        seen[slot] = true;
                        order.push_back(slot);
                    }
                } else {
                    for (std::size_t i = 0; i < count; ++i) order.push_back(i);
                }
            }
            require(!(fields >> extra));
            enabled = true;
            return;
        }
    }

    void before(const std::vector<Molecule>& mol) {
        if (!enabled || independent) return;
        pairs.clear();
        for (const auto& m : mol) {
            if (m.bndlist.size() != 1) continue;
            const int x = m.bndlist.front();
            const auto& partner = m.interfaceList.at(x).interaction;
            const int j = partner.partnerIndex;
            if (j > m.index && mol.at(j).bndlist.size() == 1)
                pairs.push_back({ids.at(m.index), Id(x), ids.at(j), Id(partner.partnerIfaceIndex)});
        }
    }

    void removed() {
        if (!enabled) return;
        vacancies = Molecule::emptyMolList;
        if (!independent) {
            // A tagged rigid update visits survivors before newborns. Reusing
            // a retired slot here can change draws before finish() sorts IDs.
            // Reserve those holes for the end-of-step remap and append births.
            Molecule::emptyMolList.clear();
            return;
        }
        if (!vacancies.empty()) {
            std::vector<bool> gone(ids.size());
            for (int slot : vacancies) gone.at(slot) = true;
            order.erase(std::remove_if(order.begin(), order.end(),
                [&](std::size_t slot){ return gone.at(slot); }), order.end());
        }
    }

    // Tagged rigid restarts restore ascending member IDs in finish().
    bool reordersRigidMembers() const {
        return enabled && !independent && !vacancies.empty();
    }

    // The independent serial algorithm replaces each hole with the
    // current tail. Mirror those moves without changing the serial order.
    void removeTail(std::size_t slot) {
        if (!independent) return;
        if (slot + 1 != ids.size()) {
            ids.at(slot) = ids.back();
            order.push_back(slot);
        }
        ids.pop_back();
    }

    void compacted() {
        if (!independent || vacancies.empty()) return;
        order.erase(std::remove_if(order.begin(), order.end(),
            [&](std::size_t slot){ return slot >= ids.size(); }), order.end());
        require(order.size() == ids.size());
    }

    void finish(std::vector<Molecule>& mol, std::vector<Complex>& groups,
                std::vector<MolTemplate>& types, copyCounters& counters) {
        if (!enabled) return;
        // Only independent point births reuse vacant slots in LIFO order.
        auto allocate = [&]() {
            require(next != UINT64_MAX);
            return next++;
        };
        if (independent) {
            for (auto i = vacancies.rbegin(); i != vacancies.rend(); ++i) {
                if (mol.at(*i).isEmpty) continue;
                ids.at(*i) = allocate();
                order.push_back(*i);
            }
        }
        while (ids.size() < mol.size()) {
            if (independent) order.push_back(ids.size());
            ids.push_back(allocate());
        }
        if (independent) return;
        if (reordersRigidMembers()) {
            // RX1 uses ascending stable IDs. Repair all live references
            // before the next cell-list rebuild, including encounter peers.
            std::vector<int> order, map(mol.size(), -1);
            for (const auto& m : mol) if (!m.isEmpty) order.push_back(m.index);
            std::sort(order.begin(), order.end(), [&](int i,int j){return ids.at(i)<ids.at(j);});
            std::vector<Molecule> live;
            std::vector<Id> kept;
            live.reserve(order.size());
            for (int i : order) {
                map.at(i) = static_cast<int>(live.size());
                live.push_back(std::move(mol.at(i)));
                kept.push_back(ids.at(i));
            }
            auto remap = [&](int& index) {
                index = map.at(index);
                require(index >= 0);
            };
            for (auto& m : live) {
                remap(m.index);
                for (auto& p : m.bndpartner) remap(p);
                for (auto& s : m.interfaceList)
                    if (s.isBound) remap(s.interaction.partnerIndex);
                for (auto& p : m.currlist) remap(p);
            }
            for (auto& g : groups) if (!g.isEmpty)
                for (auto& i : g.memberList) remap(i);
            for (auto& list : counters.bindPairList)
                for (auto& i : list) remap(i);
            for (auto& type : types) {
                for (auto& i : type.monomerList) remap(i);
                // In a mixed system the sampling list follows the
                // declaration order of released partners and births.
                // Keep the established single-template restart order.
                if (types.size() == 1)
                    std::sort(type.monomerList.begin(), type.monomerList.end());
            }
            mol.swap(live);
            ids.swap(kept);
            Molecule::emptyMolList.clear();
        }
        auto free = [&](Id id) {
            auto i = std::lower_bound(ids.begin(), ids.end(), id);
            return i != ids.end() && *i == id && mol.at(i-ids.begin()).bndlist.empty();
        };
        pairs.erase(std::remove_if(pairs.begin(), pairs.end(), [&](const Link& e){
            return !free(e.a) || !free(e.b);
        }), pairs.end());
    }

    std::string record(long long step) const {
        if (!enabled) return {};
        std::ostringstream data;
        data << step << ' ' << next << ' ' << ids.size();
        for (Id id : ids) data << ' ' << id;
        data << ' ' << pairs.size();
        for (const auto& e : pairs) data << ' ' << e.a << ' ' << e.x << ' ' << e.b << ' ' << e.y;
        if (independent && !std::is_sorted(order.begin(), order.end())) {
            data << " RO1 " << order.size();
            for (std::size_t slot : order) data << ' ' << slot;
        }
        return " RX1 " + std::to_string(checksum(data.str())) + " " + data.str();
    }
};
