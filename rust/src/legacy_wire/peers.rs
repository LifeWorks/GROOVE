//! Mixed ownership rounds with a dedicated C++ pose peer for each slab.
use super::{diffusion::Motion, Message, Neighborhood, RankNeighborhood, Result, SlabDiffusion};
use crate::distributed::Exchange;

/// Route authoritative and ghost records in the first half of the team.
/// The second half participates in the same collectives with one motion
/// peer per slab. Each peer receives its owner's complete set, including
/// an explicit empty message, and returns poses before redistribution.
///
/// Every rank in the second half must follow the paired protocol. Ordinary
/// routes and gathers on this view each require one team-wide route with
/// empty peer contributions. A pose round requires two team-wide routes.
/// A diffusion round adds two routes for the rank's generator.
pub struct PairedSlabs<'a> {
    world: &'a mut dyn Exchange,
    slabs: usize,
}

impl<'a> PairedSlabs<'a> {
    pub fn new(world: &'a mut dyn Exchange) -> Result<Self> {
        let slabs = world.size() / 2;
        if world.rank() >= slabs || world.size() != 2 * slabs {
            return Err("expected a slab owner followed by an equally sized peer group".into());
        }
        Ok(Self { world, slabs })
    }

    /// Return the updated source set. Only this rank's authoritative
    /// records leave for the peer. The caller can now redistribute them
    /// with the same grid or a new one.
    pub fn exchange_poses(&mut self, state: &RankNeighborhood) -> Result<Neighborhood> {
        self.dispatch(state.owned.records().encode()?)?;
        let data = self.response()?;
        accept(
            &state.owned,
            Message::decode(&data)?,
            self.rank() + self.slabs,
        )
    }

    /// Delegate a translational proposal to this slab's C++ motion peer.
    /// Dispatch the ordinary owner records, then dt (little-endian f64)
    /// followed by the slab's GSL state. The peer returns the ordinary
    /// pose reply and the advanced GSL state in two separate rounds.
    pub fn exchange_translations(
        &mut self,
        state: &RankNeighborhood,
        stream: &mut SlabDiffusion,
        dt: f64,
    ) -> Result<Neighborhood> {
        self.exchange_motion(state, stream, dt, Motion::Translation)
    }

    /// Ask the paired peer for box-space rigid poses. The rigid
    /// request adds a leading 1 before the time step and GSL state.
    /// Replies use the same pose projection as translation-only steps.
    pub fn exchange_rigid_motion(
        &mut self,
        state: &RankNeighborhood,
        stream: &mut SlabDiffusion,
        dt: f64,
    ) -> Result<Neighborhood> {
        self.exchange_motion(state, stream, dt, Motion::Rigid)
    }

    fn exchange_motion(
        &mut self,
        state: &RankNeighborhood,
        stream: &mut SlabDiffusion,
        dt: f64,
        motion: Motion,
    ) -> Result<Neighborhood> {
        SlabDiffusion::validate(state, dt, motion)?;
        let mut input = Vec::new();
        if motion == Motion::Rigid {
            input.push(1);
        }
        input.extend(dt.to_le_bytes());
        input.extend(stream.gsl_state());
        self.dispatch(state.owned.records().encode()?)?;
        self.dispatch(input)?;
        let data = self.response()?;
        let updated = self.response()?;
        let next = accept(
            &state.owned,
            Message::decode(&data)?,
            self.rank() + self.slabs,
        )?;
        *stream = SlabDiffusion::from_gsl(&updated)?;
        Ok(next)
    }

    fn dispatch(&mut self, packet: Vec<u8>) -> Result<()> {
        let peer = self.rank() + self.slabs;
        let mut send = vec![vec![]; self.world.size()];
        send[peer] = packet;
        let first = self.world.route(send)?;
        if first.len() != self.world.size() || first.iter().any(|p| !p.is_empty()) {
            return Err("unexpected contributor during pose dispatch".into());
        }
        Ok(())
    }

    fn response(&mut self) -> Result<Vec<u8>> {
        let peer = self.rank() + self.slabs;
        let mut replies = self.world.route(vec![vec![]; self.world.size()])?;
        if replies.len() != self.world.size() {
            return Err("incomplete pose response".into());
        }
        let data = replies.swap_remove(peer);
        if data.is_empty() || replies.iter().any(|p| !p.is_empty()) {
            return Err("expected exactly one paired pose response".into());
        }
        Ok(data)
    }
}

impl Exchange for PairedSlabs<'_> {
    fn size(&self) -> usize {
        self.slabs
    }

    fn rank(&self) -> usize {
        self.world.rank()
    }

    fn gather(&mut self, row: &[u8]) -> Result<Vec<Vec<u8>>> {
        self.route(vec![row.to_vec(); self.slabs])
    }

    fn route(&mut self, mut outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
        if outgoing.len() != self.slabs {
            return Err("expected one destination per paired slab".into());
        }
        outgoing.resize_with(self.world.size(), Vec::new);
        let mut incoming = self.world.route(outgoing)?;
        if incoming.len() != self.world.size()
            || incoming[self.slabs..].iter().any(|p| !p.is_empty())
        {
            return Err("unexpected peer during slab exchange".into());
        }
        incoming.truncate(self.slabs);
        Ok(incoming)
    }
}

// Reconcile the original serializer's per-class fields. This pass
// permits new geometric positions and the motion peer's owner tag.
// Joins and splits must go through the separate owner claim phase.
fn accept(owned: &Neighborhood, reply: Message, peer: usize) -> Result<Neighborhood> {
    let mut expected = owned.records().clone();
    expected.apply_cpp_class_fields();
    for (m, update) in expected.molecules.iter_mut().zip(&reply.molecules) {
        m.center = update.center;
        for (site, result) in m.sites.iter_mut().zip(&update.sites) {
            site.position = result.position;
        }
    }
    for (g, update) in expected.complexes.iter_mut().zip(&reply.complexes) {
        g.center = update.center;
        g.temporary_center = update.temporary_center;
        g.owner = i32::try_from(peer).map_err(|_| "invalid legacy pose peer")?;
    }
    if expected != reply {
        return Err("legacy peer changed records outside the pose update".into());
    }
    let mut next = Neighborhood::default();
    next.apply(&reply)?;
    Ok(next)
}
