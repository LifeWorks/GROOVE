#include "reactions/shared_reaction_functions.hpp"
#include "reactions/unimolecular/unimolecular_reactions.hpp"
#include "tracing.hpp"
#include <algorithm>

void create_molecule_and_complex_from_transmission_rxn(int parentMolIndex, int& newMolIndex, int& newComIndex,
    MolTemplate& createdMolTemp, Parameters& params, const TransmissionRxn& currRxn, SimulVolume& simulVolume,
    std::vector<Molecule>& moleculeList, std::vector<Complex>& complexList,
    std::vector<MolTemplate>& molTemplateList, const std::vector<ForwardRxn>& forwardRxns, const Membrane& membraneObject,
    const Coord& newPos)
{
    // A transmission changes one monomer in place. Reusing the previous
    // parent's slot shifts later motion draws to different particles.
    auto& parent = moleculeList.at(parentMolIndex);
    newMolIndex = parentMolIndex;
    newComIndex = parent.myComIndex;
    auto& cell = simulVolume.subCellList.at(parent.mySubVolIndex).memberMolList;
    cell.erase(std::remove(cell.begin(), cell.end(), parentMolIndex), cell.end());

    Molecule candidate;
    bool retry = false;
    do {
        candidate = initialize_molecule_after_transmission_reaction(
            parentMolIndex, parent, params, createdMolTemp, currRxn, newPos, retry, membraneObject);
        retry = true;
    } while (moleculeOverlaps(params, simulVolume, candidate, moleculeList, complexList,
                              forwardRxns, molTemplateList, membraneObject));

    --MolTemplate::numEachMolType[parent.molTypeIndex];
    ++MolTemplate::numEachMolType[createdMolTemp.molTypeIndex];
    params.numTotalUnits -= parent.interfaceList.size();
    params.numTotalUnits += candidate.interfaceList.size();
    parent = std::move(candidate);
    moleculeList[newMolIndex].myComIndex = newComIndex;
    moleculeList[newMolIndex].trajStatus = TrajStatus::propagated;
    moleculeList[newMolIndex].isDissociated = true;
    complexList[newComIndex] = Complex { newComIndex, moleculeList.at(newMolIndex), createdMolTemp };
    complexList[newComIndex].trajStatus = TrajStatus::propagated;

    // add to monomerList if canDestroy = true
    {
        Molecule& oneMol { moleculeList[newMolIndex] };
        MolTemplate& oneTemp { molTemplateList[oneMol.molTypeIndex] };
        if (oneTemp.canDestroy) {
            oneTemp.monomerList.emplace_back(oneMol.index);
        }
    }
}
