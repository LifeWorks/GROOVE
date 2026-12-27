//! Mapping shared by both directions of the 1.4 restart exchange.
use super::{json::J, wire::Wire};
use crate::Result;

impl Wire<'_> {
    pub fn records(&mut self, root: &mut J) -> Result<()> {
        let params = self.field(root, "parameters")?;
        self.parameters(params)?;
        let types = params.get("numMolTypes")?.count()?;
        let membrane = params.get("implicitLipidParams")?;
        let compartment = membrane.get("hasCompartment")?.flag()?;
        let implicit = membrane.get("implicitLipid")?.flag()?;
        let states = params.get("membrane")?.get("nStates")?.count()?;
        self.templates(self.field(root, "molTemplates")?, types)?;
        self.reactions(self.field(root, "reactions")?)?;
        self.particles(self.field(root, "molecules")?, compartment)?;
        self.complexes(self.field(root, "complexes")?)?;
        self.literal("#Observables")?;
        self.list(root, "observables", None, |w, o| w.row(o, "sname ivalue"))?;
        self.counters(self.field(root, "counterArrays")?)?;
        if !self.internal && implicit && (!self.reading() || self.peek() == Some("#ImplicitLipid"))
        {
            self.literal("#ImplicitLipid")?;
            let pool = self.field(root, "implicitLipid")?;
            self.vector(
                "numberOfProteinEachState",
                pool,
                "numberOfProteinEachState",
                'i',
                Some(states),
            )?;
            let n = self.size("binding2DTable", self.field(pool, "binding2DTable")?)?;
            self.list(pool, "binding2DTable", Some(n), |w, v| {
                w.row(v, "fka fDtot fkb fprobability")
            })?;
        }
        if self.reading() && self.peek().is_some() {
            return Err("unexpected positional restart suffix".into());
        }
        Ok(())
    }

    fn parameters(&mut self, p: &mut J) -> Result<()> {
        self.literal("#Parameters--update these for restart")?;
        for (key, spec) in [
            ("numItr", "inItr"),
            ("currItr", "isimItr"),
            ("currSimTime (s)", "fcurrSimTime"),
            ("numMolTypes", "inumMolTypes"),
            ("numTotalSpecies", "inumTotalSpecies"),
            ("numComplexs", "inumTotalComplex"),
            ("numTotalUnits", "inumTotalUnits"),
            ("numLipids", "inumLipids"),
            ("timestep", "ftimeStep"),
            ("max2DRxns", "imax2DRxns"),
        ] {
            self.fields(key, p, spec)?;
        }
        self.vector("simulDimensions", p, "waterBox", 'f', Some(3))?;
        let membrane = self.field(p, "membrane")?;
        self.fields(
            "membrane",
            membrane,
            "iimplicitlipidIndex inSites inStates iNo_free_lipids iNo_protein ftotalSA",
        )?;
        let states = membrane.get("nStates")?.count()?;
        self.vector(
            "implicitLipidStates",
            p,
            "numberOfFreeLipidsEachState",
            'i',
            Some(states),
        )?;
        let geom = self.field(p, "implicitLipidParams")?;
        self.fields(
            "implicitLipidsParams",
            geom,
            "bimplicitLipid bTwoD bisBox bisSphere fsphereR bhasCompartment fcompartmentR",
        )?;
        if !self.internal && geom.get("hasCompartment")?.flag()? {
            for key in ["compartmentSiteD", "compartmentSiteRho"] {
                self.fields(key, p, &format!("fmembrane/{key}"))?;
            }
        } else if self.reading() {
            for key in ["compartmentSiteD", "compartmentSiteRho"] {
                self.field(p, "membrane")?.set(key, J::Real(0.))?;
            }
        }
        for (key, spec) in [
            ("ifaceOverlapSepLimit", "foverlapSepLimit"),
            ("rMaxLimit", "frMaxLimit"),
            ("timeWrite", "itimeWrite"),
            ("trajWrite", "itrajWrite"),
            ("restartWrite", "irestartWrite"),
            ("pdbWrite", "ipdbWrite"),
            ("accocDissocWrite", "bassocDissocWrite"),
            ("checkPoint", "icheckPoint"),
            ("scaleMaxDisplace", "fscaleMaxDisplace"),
            ("transitionWrite", "itransitionWrite"),
            ("clusterOverlapCheck", "bclusterOverlapCheck"),
            ("RNGwrite", "brngwrite"),
            ("bondedComplexWrite", "ibondedComplexWrite"),
        ] {
            self.fields(key, p, spec)?;
        }
        self.ints(p, "lastUpdateTransition")?;
        if !self.internal
            && (!self.reading()
                || self
                    .peek()
                    .is_some_and(|s| s.starts_with("#NumericalSettings")))
        {
            self.literal("#NumericalSettings version = 3")?;
            let settings = self.field(p, "numerics")?;
            for (name, _) in crate::numerics::Numerics::default().named() {
                let kind = if name == "vec3DCoordinatePrecision" {
                    'i'
                } else {
                    'f'
                };
                self.fields(name, settings, &format!("{kind}{name}"))?;
            }
            self.literal("#EndNumericalSettings")?;
        }
        Ok(())
    }

    fn templates(&mut self, templates: &mut J, types: usize) -> Result<()> {
        self.literal("#MolTemplates")?;
        self.ints(templates, "numEachMolType")?;
        self.ints(templates, "absToRelIface")?;
        self.row(templates, "itotalNumOfStates")?;
        self.list(templates,"templates",Some(types),|w,t| {
            w.row(t,"imolTypeIndex smolName")?;
            w.row(t,"icopies fmass fradius")?;
            w.row(t,"bisLipid bisImplicitLipid bisRod bisPoint bcheckOverlap bcountTransition itransitionMatrixSize boutsideCompartment binsideCompartment bcrossesCompartment itransmissionRxnIndex")?;
            for key in ["comCoord","D","Dr"]{w.vec3(t,key)?;}
            w.ints(t,"rxnPartners")?;
            w.list(t,"bondList",None,|w,bond|w.vector("",bond,"",'i',Some(2)))?;
            w.list(t,"interfaces",None,|w,i| {
                w.row(i,"iindex sname")?;
                w.vec3(i,"coord")?;
                w.list(i,"states",None,|w,state| {
                    w.row(state,"iindex ciden")?;
                    for key in ["rxnPartners","myForwardRxns","myCreateDestructRxns"] {w.ints(state,key)?;}
                    w.pairs(state,"stateChangeRxns")
                })
            })?;
            w.ints(t,"ifacesWithStates")?;
            w.ints(t,"monomerList")?;
            if t.get("countTransition")?.flag()? {
                let n=t.get("transitionMatrixSize")?.count()?;
                w.list(t,"lifeTime",Some(n),|w,row|w.vector("",row,"",'f',None))?;
                w.literal("")?;
                w.list(t,"transitionMatrix",Some(n),|w,row|w.vector("",row,"",'i',Some(n)))?;
                w.literal("")?;
            }
            Ok(())
        })
    }

    fn pairs(&mut self, obj: &mut J, key: &str) -> Result<()> {
        let item = self.field(obj, key)?;
        if self.reading() {
            let mut input = self.next()?.split_ascii_whitespace();
            let n: usize = input
                .next()
                .ok_or("missing number of state pairs")?
                .parse()
                .map_err(|_| "invalid number of state pairs")?;
            let mut pairs = Vec::new();
            for _ in 0..n {
                let mut pair = Vec::new();
                for _ in 0..2 {
                    let index = input
                        .next()
                        .ok_or("missing state pair")?
                        .parse()
                        .map_err(|_| "invalid state pair")?;
                    pair.push(J::Int(index));
                }
                pairs.push(J::Array(pair));
            }
            if input.next().is_some() {
                return Err("unexpected state pair".into());
            }
            *item = J::Array(pairs);
        } else {
            let pairs = item.array()?;
            let mut text = pairs.len().to_string();
            for pair in pairs {
                let [a, b] = pair.array()? else {
                    return Err("expected two state indices".into());
                };
                text.push_str(&format!(" {} {}", a.int()?, b.int()?));
            }
            self.write(&text);
        }
        Ok(())
    }

    fn particles(&mut self, mols: &mut J, compartment: bool) -> Result<()> {
        self.literal("#All Molecules and coordinates")?;
        self.row(mols, "icount inumberOfMolecules")?;
        let n = mols.get("count")?.count()?;
        self.list(mols,"list",Some(n),|w,p|{
            w.row(p,"iindex bisEmpty imyComIndex imolTypeIndex imySubVolIndex")?;
            if compartment && !w.internal {
                w.row(p,"fmass bisLipid bisImplicitLipid ilinksToSurface bisPromoter bisEmpty benforceCompartmentBC")?;
            } else {
                w.row(p,"fmass bisLipid bisImplicitLipid ilinksToSurface bisPromoter bisEmpty")?;
                if w.reading(){p.set("enforceCompartmentBC",J::Bool(false))?;}
            }
            w.vec3(p,"comCoord")?;
            for key in ["freelist","bndlist","bndpartner"] {w.ints(p,key)?;}
            w.list(p,"interfaceList",None,|w,i|{
                w.row(i,"iindex irelIndex imolTypeIndex istateIndex cstateIden bisBound")?;
                w.vec3(i,"coord")?;
                if i.get("isBound")?.flag()? {
                    w.row(w.field(i,"interaction")?,"ipartnerIndex ipartnerIfaceIndex iconjBackRxn")?;
                }
                Ok(())
            })?;
            for key in ["prevlist","prevmyface","prevpface"] {w.ints(p,key)?;}
            for key in ["prevnorm","ps_prev","prevsep"] {w.vector("",p,key,'f',None)?;}
            Ok(())
        })?;
        self.ints(mols, "emptyMolList")
    }

    fn complexes(&mut self, coms: &mut J) -> Result<()> {
        self.literal("#All Complexes and their components")?;
        self.row(coms, "icount inumberOfComplexes")?;
        let n = coms.get("count")?.count()?;
        self.list(coms, "list", Some(n), |w, c| {
            w.row(c, "iindex bisEmpty fradius fmass")?;
            w.row(c, "ilinksToSurface iiLipidIndex bOnSurface")?;
            w.row(c, "bonFiber")?;
            for key in ["comCoord", "D", "Dr"] {
                w.vec3(c, key)?;
            }
            for key in ["memberList", "numEachMol", "lastNumberUpdateItrEachMol"] {
                w.ints(c, key)?;
            }
            Ok(())
        })?;
        self.ints(coms, "emptyComList")
    }
    fn counters(&mut self, c: &mut J) -> Result<()> {
        self.literal("#counterArrays.NLoops .nCancels")?;
        self.row(c,"inLoops inCancelOverlapPartner inCancelOverlapSystem inCancelDisplace2D inCancelDisplace3D inCancelDisplace3Dto2D inCancelSpanBox inAssocSuccess ieventArraySize")?;
        let n = c.get("eventArraySize")?.count()?;
        for key in ["events3D", "events3Dto2D", "events2D"] {
            self.vector("", c, key, 'i', Some(n))?;
        }
        self.literal("#counterArrays.bindPairList")?;
        self.list(c, "bindPairList", None, |w, v| {
            let count = w.size("", v)?;
            w.vector("", v, "", 'i', Some(count))
        })
    }
}
