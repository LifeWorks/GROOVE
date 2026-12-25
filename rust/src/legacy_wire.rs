//! Transient molecule and complex messages from C++ 8159fc9, little-endian
//! LP64 builds. These records carry rank-local indices and global IDs.
//! They do not contain RNG, model identity, or complete encounter history.
//! Never substitute a message for a restart or a versioned Rust MPI record.
use crate::Result;
mod diffusion;
pub use diffusion::SlabDiffusion;
mod ownership;
pub use ownership::RankNeighborhood;
mod peers;
pub use peers::PairedSlabs;
mod receiver;
pub use receiver::Neighborhood;
mod topology;
pub use topology::{Member, Partner, Topology};

trait Field: Sized {
    const MIN_BYTES: usize;
    fn read(input: &mut &[u8]) -> Result<Self>;
    fn write(&self, out: &mut Vec<u8>) -> Result<()>;
}

macro_rules! scalar {
    ($t:ty) => {
        impl Field for $t {
            const MIN_BYTES: usize = std::mem::size_of::<Self>();
            fn read(input: &mut &[u8]) -> Result<Self> {
                let bytes = input
                    .split_off(..Self::MIN_BYTES)
                    .ok_or("truncated C++ MPI field")?;
                Ok(Self::from_le_bytes(
                    bytes.try_into().expect("exact scalar width"),
                ))
            }
            fn write(&self, out: &mut Vec<u8>) -> Result<()> {
                out.extend_from_slice(&self.to_le_bytes());
                Ok(())
            }
        }
    };
}
scalar!(u8);
scalar!(i32);
scalar!(i64);
scalar!(u64);
scalar!(f64);

impl Field for bool {
    const MIN_BYTES: usize = 1;
    fn read(input: &mut &[u8]) -> Result<Self> {
        match u8::read(input)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("invalid C++ MPI boolean".into()),
        }
    }
    fn write(&self, out: &mut Vec<u8>) -> Result<()> {
        u8::from(*self).write(out)
    }
}

impl<const N: usize> Field for [f64; N] {
    const MIN_BYTES: usize = N * 8;
    fn read(input: &mut &[u8]) -> Result<Self> {
        let mut a = [0.; N];
        for x in &mut a {
            *x = f64::read(input)?;
        }
        Ok(a)
    }
    fn write(&self, out: &mut Vec<u8>) -> Result<()> {
        for x in self {
            x.write(out)?;
        }
        Ok(())
    }
}

fn fields<T: Field>(input: &mut &[u8], count: usize) -> Result<Vec<T>> {
    if count > input.len() / T::MIN_BYTES {
        return Err("invalid C++ MPI count or truncated record".into());
    }
    let mut data = Vec::new();
    data.try_reserve_exact(count)
        .map_err(|_| "C++ MPI allocation failed")?;
    for _ in 0..count {
        data.push(T::read(input)?);
    }
    Ok(data)
}
impl<T: Field> Field for Vec<T> {
    const MIN_BYTES: usize = 4;
    fn read(input: &mut &[u8]) -> Result<Self> {
        let count = usize::try_from(i32::read(input)?).map_err(|_| "negative C++ MPI count")?;
        fields(input, count)
    }
    fn write(&self, out: &mut Vec<u8>) -> Result<()> {
        i32::try_from(self.len())
            .map_err(|_| "C++ MPI vector length overflow")?
            .write(out)?;
        for item in self {
            item.write(out)?;
        }
        Ok(())
    }
}

// The two directions must have exactly the same field order. The original
// format has no padding, even at unaligned offsets following a bool.
macro_rules! record {
    ($name:ident {$($key:ident:$t:ty),+ $(,)?})=>{
        #[derive(Clone,Debug,Default,PartialEq)]
        pub struct $name {$(pub $key:$t,)+}
        impl Field for $name {
            const MIN_BYTES:usize=0 $(+ <$t as Field>::MIN_BYTES)+;
            fn read(input:&mut &[u8])->Result<Self>{
                Ok(Self{$($key:<$t as Field>::read(input)?,)+})
            }
            fn write(&self,out:&mut Vec<u8>)->Result<()> {
                $(self.$key.write(out)?;)+
                Ok(())
            }
        }
    };
}

record!(Interface {
    position: [f64; 3],
    state_label: u8,
    state: i32,
    index: i32,
    relative: i32,
    kind: i32,
    bound: bool,
    exclude_volume: bool,
    partner_index: i32,
    partner_site: i32,
    back_reaction: i32,
    partner_id: i32,
});

record!(Molecule {
    complex_index:i32, kind:i32, cell:i32, index:i32, mass:f64, lipid:bool,
    center:[f64;3], sites:Vec<Interface>, empty:bool, trajectory:i32,
    implicit:bool, surface_links:i32, molecule_count:i32,
    free:Vec<i32>, bound:Vec<i32>, partners:Vec<i32>, id:i32, complex_id:i32,
});

record!(Complex {
    center:[f64;3], index:i32, radius:f64, mass:f64, members:Vec<i32>,
    counts:Vec<i32>, last_updates:Vec<i64>, diffusion:[f64;3], rotation:[f64;3],
    empty:bool, on_surface:bool, temporary_surface:bool, complex_count:i32,
    complex_types:i32, molecule_types:i32, observations:Vec<i32>, surface_links:i32,
    lipid_index:i32, cross_count:i32, trajectory:i32,
    translation_with_magnitude:[f64;4], angles:[f64;3], temporary_center:[f64;3],
    id:i32, owner:i32,
});

/// One neighbor send, captured immediately before MPI_Isend. The legacy
/// sender uses int for molecule count and size_t for complex count.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Message {
    pub molecules: Vec<Molecule>,
    pub complexes: Vec<Complex>,
}

impl Message {
    /// Reproduce a C++ peer decoding this message and serializing it again.
    /// The final record of each class sets its process-wide counters, even
    /// when a combined neighborhood contains records from different senders.
    /// Call only when modeling that round trip. Raw encode and receive keep
    /// the individual sender fields and do not invoke this transformation.
    pub fn apply_cpp_class_fields(&mut self) {
        if let Some((last, earlier)) = self.molecules.split_last_mut() {
            for molecule in earlier {
                molecule.molecule_count = last.molecule_count;
            }
        }
        if let Some((last, earlier)) = self.complexes.split_last_mut() {
            for group in earlier {
                group.complex_count = last.complex_count;
                group.complex_types = last.complex_types;
                group.molecule_types = last.molecule_types;
                group.observations.clone_from(&last.observations);
            }
        }
    }

    /// Decode exactly one complete send, without applying it to a rank.
    pub fn decode(mut input: &[u8]) -> Result<Self> {
        let molecules = Vec::read(&mut input)?;
        let n =
            usize::try_from(u64::read(&mut input)?).map_err(|_| "C++ complex count overflow")?;
        let complexes = fields(&mut input, n)?;
        if !input.is_empty() {
            return Err("trailing C++ MPI bytes".into());
        }
        let result = Self {
            molecules,
            complexes,
        };
        result.validate()?;
        Ok(result)
    }

    fn validate(&self) -> Result<()> {
        let valid =
            |status: i32, p: [f64; 3]| (0..=2).contains(&status) && p.iter().all(|x| x.is_finite());
        for mol in &self.molecules {
            if !valid(mol.trajectory, mol.center)
                || !mol.mass.is_finite()
                || mol
                    .sites
                    .iter()
                    .any(|s| !s.position.iter().all(|x| x.is_finite()))
            {
                return Err("invalid C++ MPI molecule".into());
            }
        }
        for group in &self.complexes {
            if !valid(group.trajectory, group.center)
                || !group.radius.is_finite()
                || !group.mass.is_finite()
            {
                return Err("invalid C++ MPI complex".into());
            }
        }
        Ok(())
    }

    /// Reconstruct the original LP64 byte layout. No native Rust IDs or
    /// rank ownership are inferred from fields that were never sent.
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut bytes = Vec::new();
        self.molecules.write(&mut bytes)?;
        (self.complexes.len() as u64).write(&mut bytes)?;
        for item in &self.complexes {
            item.write(&mut bytes)?;
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_wire_round_trip() {
        let site = Interface {
            state_label: b'b',
            partner_id: 39,
            bound: true,
            ..Default::default()
        };
        let molecule = Molecule {
            sites: vec![site],
            id: 20,
            partners: vec![39],
            center: [1., -0., -2.5],
            ..Default::default()
        };
        let group = Complex {
            members: vec![20, 39],
            last_updates: vec![i64::MAX],
            owner: 1,
            ..Default::default()
        };
        let expected = Message {
            molecules: vec![molecule],
            complexes: vec![group],
        };
        let data = expected.encode().unwrap();
        let restored = Message::decode(&data).unwrap();
        assert_eq!(restored, expected);
        assert_eq!(restored.encode().unwrap(), data);
        for n in 0..data.len() {
            assert!(Message::decode(&data[..n]).is_err(), "accepted {n}");
        }
        let mut extra = data.clone();
        extra.push(0);
        assert!(Message::decode(&extra).is_err());
        // The count prefix is outside the first molecule.
        let lipid = 4 + 4 * 4 + 8;
        let sites = lipid + 1 + 3 * 8;
        assert_eq!(data[lipid], 0);
        assert_eq!(data[sites..sites + 4], 1i32.to_le_bytes());
        for (i, raw, why) in [
            (
                0,
                &i32::MAX.to_le_bytes()[..],
                "invalid C++ MPI count or truncated record",
            ),
            (lipid, &[2][..], "invalid C++ MPI boolean"),
            (sites, &(-1i32).to_le_bytes()[..], "negative C++ MPI count"),
        ] {
            let mut broken = data.clone();
            broken[i..i + raw.len()].copy_from_slice(raw);
            assert_eq!(Message::decode(&broken).unwrap_err(), why);
        }
    }

    #[test]
    fn legacy_wire_empty_neighbor() {
        let empty = Message::decode(&[0; 12]).unwrap();
        assert_eq!(empty, Message::default());
        assert_eq!(empty.encode().unwrap(), [0; 12]);
        let mut huge = [0; 12];
        huge[4..].fill(255);
        assert!(Message::decode(&huge).is_err());
    }
}
