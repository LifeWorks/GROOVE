#pragma once

#include "io/io.hpp"
#include <algorithm>
#include <cctype>
#include <cmath>
#include <iomanip>
#include <sstream>

// TX1 extends only the compartment geometry row. Legacy transmission
// records contain the entire species, so an interface cannot be guessed.
namespace compartment_restart {
inline void require(bool ok, const std::string& what)
{
    if (!ok)
        throw std::string("Invalid compartment restart: ") + what;
}

inline void write(std::ostream& out, const Membrane& m, const std::vector<TransmissionRxn>& reactions)
{
    if (!m.hasCompartment)
        return;
    const auto flags = out.flags();
    out << " TX1 " << std::scientific << m.droplet.D << ' ' << m.droplet.rho << ' ' << reactions.size();
    for (const auto& r : reactions) {
        if (r.reactantListNew.size() != 1 || r.productListNew.size() != 1)
            throw std::runtime_error("compartment restart needs one selected site on each side");
        out << ' ' << r.reactantListNew.front().ifaceName << ' ' << r.productListNew.front().ifaceName
            << ' ' << r.bindRadius;
    }
    out.flags(flags);
}

inline double number(const std::map<std::string, std::string>& fields, const std::string& key)
{
    const auto it = fields.find(key);
    require(it != fields.end(), "missing " + key);
    std::istringstream input(it->second);
    double x;
    std::string extra;
    require((input >> x) && std::isfinite(x) && !(input >> extra), "invalid " + key);
    return x;
}

// Read just the omitted parameters of the supported legacy reversible
// monomer rule. Calling parse_input here would mutate global species IDs.
inline std::string legacy(const std::string& file, const Membrane& membrane,
    const std::vector<TransmissionRxn>& reactions)
{
    require(!file.empty(), "legacy file needs the matching -f model.inp or a TX1 conversion");
    std::ifstream input(file);
    require(input.good() && reactions.size() == 2, "expected a paired model with one reversible transfer");
    std::map<std::string, std::string> fields;
    std::string line, expression;
    bool active = false;
    while (std::getline(input, line)) {
        line = line.substr(0, line.find('#'));
        line.erase(std::remove_if(line.begin(), line.end(), [](unsigned char c){return std::isspace(c);}), line.end());
        if (line.empty()) continue;
        if (line.find("->") != std::string::npos) {
            active = line.find("compartment()") != std::string::npos;
            if (active) {
                require(expression.empty(), "ambiguous transfer");
                expression = line;
            }
            continue;
        }
        const auto eq = line.find('=');
        if (eq == std::string::npos) continue;
        std::string key = line.substr(0, eq);
        std::transform(key.begin(), key.end(), key.begin(), [](unsigned char c){return std::tolower(c);});
        if (key == "compartmentsited" || key == "compartmentsiterho" || key == "compartmentr"
            || (active && (key == "sigma" || key == "onrate3dka" || key == "offratekb")))
            require(fields.emplace(key, line.substr(eq + 1)).second, "duplicate " + key);
    }
    require(number(fields,"compartmentr") == membrane.compartmentR, "different compartment radius");
    const auto& f = reactions[0];
    const auto& b = reactions[1];
    require(f.rateList.size() == 1 && b.rateList.size() == 1
        && number(fields,"onrate3dka") == f.rateList.front().rate
        && number(fields,"offratekb") == b.rateList.front().rate, "different transfer rates");
    require(f.reactantMolList.size() == 1 && f.productMolList.size() == 1
        && b.reactantMolList.size() == 1 && b.productMolList.size() == 1
        && f.reactantMolList.front().molName == b.productMolList.front().molName
        && f.productMolList.front().molName == b.reactantMolList.front().molName, "transfer directions");
    const auto& from = f.reactantMolList.front();
    const auto& to = f.productMolList.front();
    for (const auto& a : from.interfaceList) {
        for (const auto& z : to.interfaceList) {
            if (expression != from.molName + "(" + a.ifaceName + ")+compartment()<->"
                    + to.molName + "(" + z.ifaceName + ")+compartment()") continue;
            std::ostringstream row;
            const auto sigma = number(fields, "sigma");
            row << std::setprecision(17) << "TX1 " << number(fields, "compartmentsited") << ' '
                << number(fields,"compartmentsiterho") << " 2 "
                << a.ifaceName << ' ' << z.ifaceName << ' ' << sigma << ' '
                << z.ifaceName << ' ' << a.ifaceName << ' ' << sigma;
            return row.str();
        }
    }
    throw std::string("Invalid compartment restart: missing or mismatched transfer expression");
}

inline RxnIface selected(const std::vector<TransmissionRxn::TransmissionMol>& side,
    const std::vector<MolTemplate>& types, const std::string& name)
{
    require(side.size() == 1, "expected one body");
    const auto& body = side.front();
    require(body.molTypeIndex >= 0 && static_cast<size_t>(body.molTypeIndex) < types.size(), "transfer type");
    const auto& t = types[body.molTypeIndex];
    require(t.molName == body.molName && t.interfaceList.size() == body.interfaceList.size(), "transfer template");
    const RxnIface* chosen = nullptr;
    for (size_t i=0; i<body.interfaceList.size(); ++i) {
        const auto& site = body.interfaceList[i];
        require(site.relIfaceIndex == static_cast<int>(i) && site.molTypeIndex == body.molTypeIndex
            && site.ifaceName == t.interfaceList[i].name, "transfer site index");
        if (site.ifaceName == name) {
            require(!chosen, "ambiguous site");
            chosen = &site;
        }
    }
    require(chosen, "unknown site " + name);
    return *chosen;
}

inline void restore(std::string row, const std::string& file, Membrane& m,
    const std::vector<MolTemplate>& types, std::vector<TransmissionRxn>& reactions)
{
    if (!m.hasCompartment) {
        require(reactions.empty() && row.find("TX1") == std::string::npos, "unexpected transfer");
        return;
    }
    if (row.find_first_not_of(" \t\r") == std::string::npos)
        row = legacy(file, m, reactions);
    std::istringstream in(row);
    std::string tag, source, destination;
    size_t count;
    require((in >> tag >> m.droplet.D >> m.droplet.rho >> count) && tag=="TX1" && count==reactions.size()
        && std::isfinite(m.droplet.D) && m.droplet.D>=0 && std::isfinite(m.droplet.rho) && m.droplet.rho>=0
        && std::isfinite(m.compartmentR) && m.compartmentR>0, "TX1 header");
    for (size_t i=0; i<count; ++i) {
        auto& r = reactions[i];
        require((in >> source >> destination >> r.bindRadius) && r.bindRadius>0 && r.bindRadius<m.compartmentR
            && r.rateList.size()==1 && std::isfinite(r.rateList.front().rate) && r.rateList.front().rate>=0, "transfer data");
        auto src = selected(r.reactantMolList, types, source);
        auto dst = selected(r.productMolList, types, destination);
        require(types[src.molTypeIndex].transmissionRxnIndex == static_cast<int>(i), "wrong transmission index");
        r.reactantListNew.assign(1,src);
        r.productListNew.assign(1,dst);
    }
    for (const auto& t : types) {
        if (!t.crossesCompartment) continue;
        require(t.transmissionRxnIndex >= 0 && static_cast<size_t>(t.transmissionRxnIndex)<count
            && reactions[t.transmissionRxnIndex].reactantListNew.front().molTypeIndex==t.molTypeIndex, "missing transfer");
    }
    require(!(in >> tag), "extra TX1 fields");
}
} // namespace compartment_restart
