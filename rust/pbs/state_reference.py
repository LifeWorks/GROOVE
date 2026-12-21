"""Diagnostic C++ control for #105 and #106, applied only to the PBS copy."""
import sys
from pathlib import Path

root=Path(sys.argv[1])/"src/reactions"
birth=root/"initialize_molecule_after_reaction.cpp"
text=birth.read_text()
key="tmp.interfaceList[rxnIface.relIfaceIndex].stateIndex = stateItr;"
assert key in text
text=text.replace(key,key+"""
                    tmp.interfaceList[rxnIface.relIfaceIndex].index =
                        molTemplate.interfaceList[rxnIface.relIfaceIndex].stateList[stateItr].index;""",1)
birth.write_text(text)
sink=root/"check_for_unimolecular_reactions_population.cpp"
text=sink.read_text()
key="NA = static_cast<int>(oneTemp.monomerList.size());"
assert key in text
text=text.replace(key,"""std::vector<int> eligible;
                for (auto index : oneTemp.monomerList) {
                    bool matches = true;
                    for (const auto& site : oneRxn.reactantMolList.at(0).interfaceList) {
                        if (site.requiresState && moleculeList[index].interfaceList[site.relIfaceIndex].stateIden != site.requiresState)
                            matches = false;
                    }
                    if (matches) eligible.push_back(index);
                }
                NA = static_cast<int>(eligible.size());""",1)
start=text.index("NA = static_cast<int>(eligible.size());")
end=text.index("// remove the As from the monomerList",start)
text=text[:start]+text[start:end].replace("oneTemp.monomerList[randIntNum]","eligible[randIntNum]")+text[end:]
sink.write_text(text)
