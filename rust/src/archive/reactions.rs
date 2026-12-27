use super::{
    json::J,
    wire::{word, Wire},
};
use crate::Result;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Forward,
    Back,
    Population,
    Transmission,
}
use Kind::*;

impl Wire<'_> {
    pub fn reactions(&mut self, r: &mut J) -> Result<()> {
        self.literal("#Reactions")?;
        self.row(
            r,
            "inumberOfRxns inumForward inumBack inumCreateDestruct inumTransmission itotRxnSpecies",
        )?;
        for (key, count, kind) in [
            ("forward", "numForward", Forward),
            ("back", "numBack", Back),
            ("createDestruct", "numCreateDestruct", Population),
            ("transmission", "numTransmission", Transmission),
        ] {
            let n = r.get(count)?.count()?;
            self.list(r, key, Some(n), |w, v| w.rule(v, kind))?;
        }
        Ok(())
    }

    fn interface(&mut self, v: &mut J) -> Result<()> {
        self.row(v, "imolTypeIndex")?;
        self.row(v, "sifaceName iabsIfaceIndex irelIfaceIndex")?;
        self.row(v, "crequiresState brequiresInteraction")
    }

    fn participant(&mut self, m: &mut J) -> Result<()> {
        let n = if self.reading() {
            let fields: Vec<_> = self.next()?.split_ascii_whitespace().collect();
            let [index, name, count] = fields.as_slice() else {
                return Err("invalid reaction participant".into());
            };
            *m = J::object();
            m.set(
                "molTypeIndex",
                J::Int(index.parse().map_err(|_| "invalid participant type")?),
            )?;
            m.set("molName", J::Str(word(name)?.into()))?;
            count.parse().map_err(|_| "invalid interface count")?
        } else {
            let n = m.get("interfaceList")?.array()?.len();
            self.write(&format!(
                "{} {} {n}",
                m.get("molTypeIndex")?.int()?,
                word(m.get("molName")?.string()?)?
            ));
            n
        };
        self.list(m, "interfaceList", Some(n), |w, v| w.interface(v))
    }

    fn rule(&mut self, v: &mut J, kind: Kind) -> Result<()> {
        if kind == Forward {
            self.row(v, "iabsRxnIndex irelRxnIndex srxnLabel")?;
        } else {
            self.row(v, "iabsRxnIndex irelRxnIndex")?;
        }
        if matches!(kind, Forward | Back) {
            self.row(v, "irxnType bisSymmetric bisOnMem bhasStateChange")?;
        } else {
            self.row(v, "irxnType bisOnMem")?;
        }
        let observed = if self.reading() {
            self.peek().and_then(|s| s.split_ascii_whitespace().next()) == Some("1")
        } else {
            v.get("isObserved")?.flag()?
        };
        self.row(
            v,
            match (kind == Forward, observed) {
                (true, true) => "bisObserved sobserveLabel sproductName",
                (true, false) => "bisObserved sproductName",
                (false, true) => "bisObserved sobserveLabel",
                (false, false) => "bisObserved",
            },
        )?;
        if !observed && self.reading() {
            v.set("observeLabel", J::Str(String::new()))?;
        }
        match kind {
            Forward => {
                self.row(v,"bisReversible iconjBackRxnIndex birrevRingClosure fbindRadSameCom floopCoopFactor")?;
                self.row(v, "flength3Dto2D")?;
                self.row(v, "farea3Dto1D")?;
                self.row(v,"fbindRadius aassocAngles/theta1 aassocAngles/theta2 aassocAngles/phi1 aassocAngles/phi2 aassocAngles/omega")?;
                self.vec3(v, "norm1")?;
                self.vec3(v, "norm2")?;
                self.row(v, "bexcludeVolumeBound")?;
            }
            Back => self.row(v, "iconjForwardRxnIndex")?,
            Population => self.row(v, "fcreationRadius")?,
            Transmission => (),
        }
        if matches!(kind, Forward | Back) {
            let coupled = if self.reading() {
                self.peek().is_some_and(|s| s.starts_with("1 "))
            } else {
                v.get("isCoupled")?.flag()?
            };
            self.row(v,if coupled {"bisCoupled icoupledRxn/absRxnIndex icoupledRxn/relRxnIndex icoupledRxn/rxnType scoupledRxn/label fcoupledRxn/probCoupled"}
                else {"bisCoupled"})?;
        }
        self.ints(v, "intReactantList")?;
        self.ints(v, "intProductList")?;
        if matches!(kind, Forward | Back) {
            self.endpoints(v)?;
            let change = state_change(v)?;
            if self.reading() {
                v.set("stateChangeIface", change)?;
            } else if v.get("hasStateChange")?.flag()? && v.get("stateChangeIface")? != &change {
                return Err("state change interfaces disagree with the reaction".into());
            }
        } else {
            for key in ["reactantMolList", "productMolList"] {
                self.list(v, key, None, |w, p| w.participant(p))?;
            }
        }
        self.list(v,"rateList",None,|w,r|{
            w.row(r,"arate")?;
            w.list(r,"otherIfaceLists",None,|w,l|{
                w.list(l,"",None,|w,i|w.row(i,"imolTypeIndex sifaceName iabsIfaceIndex irelIfaceIndex crequiresState brequiresInteraction"))
            })
        })?;
        if kind == Transmission && !self.internal {
            self.fields("bindRadius", v, "fbindRadius")?;
            self.endpoints(v)?;
        }
        Ok(())
    }
    fn endpoints(&mut self, v: &mut J) -> Result<()> {
        for key in ["reactantList", "productList"] {
            self.list(v, key, None, |w, i| w.interface(i))?;
        }
        Ok(())
    }
}

// The named format retains the changing leg even on a reverse rule.
// Infer it by matching the physical site, independently of table indices.
fn state_change(r: &J) -> Result<J> {
    if !r.get("hasStateChange")?.flag()? {
        let mut blank = J::object();
        for key in [
            "molTypeIndex",
            "absIfaceIndex",
            "relIfaceIndex",
            "requiresState",
        ] {
            blank.set(key, J::Int(0))?;
        }
        blank.set("ifaceName", J::Str(String::new()))?;
        blank.set("requiresInteraction", J::Bool(false))?;
        return Ok(J::Array(vec![blank.clone(), blank]));
    }
    let mut leg = None;
    for a in r.get("reactantList")?.array()? {
        for b in r.get("productList")?.array()? {
            if a.get("molTypeIndex")? == b.get("molTypeIndex")?
                && a.get("relIfaceIndex")? == b.get("relIfaceIndex")?
                && a.get("requiresState")? != b.get("requiresState")?
            {
                if leg.is_some() {
                    return Err("ambiguous changing interface".into());
                }
                leg = Some(J::Array(vec![a.clone(), b.clone()]));
            }
        }
    }
    leg.ok_or_else(|| "state change lacks a changing interface".into())
}
