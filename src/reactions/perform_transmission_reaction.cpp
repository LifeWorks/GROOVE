#include "boundary_conditions/reflect_functions.hpp"
#include "classes/class_Rxns.hpp"
#include "io/io.hpp"
#include "reactions/association/association.hpp"
#include "reactions/bimolecular/bimolecular_reactions.hpp"
#include "reactions/unimolecular/unimolecular_reactions.hpp"

#include <algorithm>
#include <cmath>
#include <iomanip>

void perform_transmission_reaction(int moleculeIndex, std::vector<Molecule>& moleculeList, std::vector<Complex>& complexList,
    std::vector<MolTemplate>& molTemplateList, Membrane& membraneObject, copyCounters& counterArrays, Parameters& params,
    std::vector<TransmissionRxn>& transmissionRxns, const std::vector<ForwardRxn>& forwardRxns, SimulVolume& simulVolume) {

    /*
    * Calculate distance between molecule and compartment.
    * Establish whether entering or exiting.  (Determined by molecule type.)
    */


    int pro1MolType = moleculeList[moleculeIndex].molTypeIndex;

    // Find distance between molecule's COM and compartment origin.
    double distanceToOrigin = moleculeList[moleculeIndex].comCoord.get_magnitude();
    int rxnIndex {molTemplateList[pro1MolType].transmissionRxnIndex};
    int molTypeIndex2 {transmissionRxns[rxnIndex].productMolList.back().molTypeIndex};
    double distToCompartment {distanceToOrigin - membraneObject.compartmentR};
    double displacement {2*distToCompartment};
    Coord currPos {moleculeList[moleculeIndex].comCoord};
    double scaler {(distanceToOrigin-displacement)/distanceToOrigin};
    Coord newPos {scaler*currPos};
    MolTemplate& oneTemp = molTemplateList[pro1MolType];

    // Invalidate encounters with the parent's former type before replacing it.
    // forbid this molecule to react with other molecules
    for (unsigned crossItr { 0 }; crossItr < moleculeList[moleculeIndex].crossbase.size(); ++crossItr) {
        int skipMol { moleculeList[moleculeIndex].crossbase[crossItr] };
        for (unsigned crossItr2 { 0 }; crossItr2 < moleculeList[skipMol].crossbase.size(); ++crossItr2) {
            if (moleculeList[skipMol].crossbase[crossItr2] == moleculeList[moleculeIndex].index){
                moleculeList[skipMol].probvec[crossItr2] = 0.0;
            }
        }
    }
    for (const auto& iface : moleculeList[moleculeIndex].interfaceList)
        --counterArrays.copyNumSpecies[iface.index];

    if (oneTemp.canDestroy) {
        auto& list = oneTemp.monomerList;
        auto it = std::find(list.begin(), list.end(), moleculeIndex);
        if (it != list.end()) list.erase(it);
    }
    int newMolIndex, newComIndex;
    create_molecule_and_complex_from_transmission_rxn(
        moleculeIndex, newMolIndex, newComIndex, molTemplateList[molTypeIndex2], params,
        transmissionRxns[rxnIndex], simulVolume, moleculeList, complexList, molTemplateList,
        forwardRxns, membraneObject, newPos);
    for (const auto& iface : moleculeList[newMolIndex].interfaceList)
        ++counterArrays.copyNumSpecies[iface.index];
}
