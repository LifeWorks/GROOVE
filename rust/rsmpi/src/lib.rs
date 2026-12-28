//! Opt-in rsmpi transport. The solver, packet encoders and ownership rules
//! live in nerdss-rs. Only the thread entering run calls MPI.
mod layout;
mod timings;

use layout::{lengths, Layout};
use mpi::{
    datatype::{Partition, PartitionMut},
    topology::SimpleCommunicator,
    traits::*,
    Count, Threading,
};
use nerdss_rs::distributed::{Exchange, ExchangeProfile};
use std::process::ExitCode;
use timings::{Timings, ALL_GATHER, ALL_TO_ALL, BROADCAST, GATHER, SCATTER};

type Result<T> = std::result::Result<T, String>;

struct World {
    comm: SimpleCommunicator,
    timings: Timings,
}

impl Exchange for World {
    fn rank(&self) -> usize {
        self.comm.rank() as usize
    }

    fn size(&self) -> usize {
        self.comm.size() as usize
    }

    fn begin_exchange_profile(&mut self) -> Result<()> {
        self.timings.begin()
    }

    fn finish_exchange_profile(&mut self) -> Result<ExchangeProfile> {
        self.timings.finish()
    }

    fn broadcast_from(&mut self, root: usize, mut packet: Vec<u8>) -> Result<Vec<u8>> {
        if root >= self.size() || (self.rank() != root && !packet.is_empty()) {
            return Err("invalid broadcast producer".into());
        }
        let source = self.comm.process_at_rank(root as i32);
        let mut header = (packet.len() as u64).to_le_bytes();
        self.timings
            .call(BROADCAST, || source.broadcast_into(&mut header[..]));
        let n =
            Count::try_from(u64::from_le_bytes(header)).map_err(|_| "invalid broadcast size")?;
        if n != 0 {
            packet.resize(n as usize, 0);
            self.timings
                .call(BROADCAST, || source.broadcast_into(&mut packet[..]));
        }
        Ok(packet)
    }

    fn scatter_from(&mut self, root: usize, tasks: Vec<Vec<u8>>) -> Result<Vec<u8>> {
        let sender = self.rank() == root;
        if root >= self.size() || tasks.len() != if sender { self.size() } else { 0 } {
            return Err("only the designated producer supplies work packets".into());
        }
        let source = self.comm.process_at_rank(root as i32);
        let headers = lengths(&tasks);
        let layout = Layout::new(&headers)?;
        let mut header = [0_u8; 8];
        self.timings.call(SCATTER, || {
            if sender {
                source.scatter_into_root(&headers[..], &mut header[..]);
            } else {
                source.scatter_into(&mut header[..]);
            }
        });
        let n = Count::try_from(u64::from_le_bytes(header)).map_err(|_| "invalid work size")?;
        // Open MPI 4 still validates the receive argument when a rank
        // has no work (#578). The advertised byte count remains zero.
        let mut packet = vec![0_u8; (n as usize).max(1)];
        packet.truncate(n as usize);
        if sender {
            let data = layout.pack(tasks);
            let send = Partition::new(&data[..], layout.counts, layout.offsets);
            self.timings.call(SCATTER, || {
                source.scatter_varcount_into_root(&send, &mut packet[..])
            });
        } else {
            self.timings
                .call(SCATTER, || source.scatter_varcount_into(&mut packet[..]));
        }
        Ok(packet)
    }

    fn collect_work(&mut self, reply: Vec<u8>) -> Result<Vec<Vec<u8>>> {
        let sink = self.comm.process_at_rank(0);
        let header = (reply.len() as u64).to_le_bytes();
        let idle = [0_u8];
        let reply = if reply.is_empty() {
            &idle[..0]
        } else {
            &reply[..]
        };
        Count::try_from(reply.len()).map_err(|_| "invalid work reply size")?;
        if self.rank() == 0 {
            let mut headers = vec![0_u8; 8 * self.size()];
            self.timings.call(GATHER, || {
                sink.gather_into_root(&header[..], &mut headers[..])
            });
            let layout = Layout::new(&headers)?;
            let mut data = layout.buffer();
            let mut recv =
                PartitionMut::new(&mut data[..], &layout.counts[..], &layout.offsets[..]);
            self.timings
                .call(GATHER, || sink.gather_varcount_into_root(reply, &mut recv));
            Ok(layout.unpack(&data))
        } else {
            self.timings.call(GATHER, || sink.gather_into(&header[..]));
            self.timings
                .call(GATHER, || sink.gather_varcount_into(reply));
            Ok(Vec::new())
        }
    }

    fn route(&mut self, outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
        let size = self.size();
        if outgoing.len() != size {
            return Err("expected one payload per rank".into());
        }
        let comm = &self.comm;
        let (headers, send_layout, mut incoming) = self.timings.pack(|| {
            let headers = lengths(&outgoing);
            let layout = Layout::new(&headers)?;
            Ok((headers, layout, vec![0_u8; 8 * size]))
        })?;
        timings::exchange!(
            self.timings,
            ALL_TO_ALL,
            comm,
            all_to_all_into,
            immediate_all_to_all_into,
            &headers[..],
            &mut incoming[..]
        );
        let (data, recv_layout, mut received) = self.timings.pack(|| {
            let layout = Layout::new(&incoming)?;
            let buffer = layout.buffer();
            Ok((send_layout.pack(outgoing), layout, buffer))
        })?;
        if let Some(stats) = &mut self.timings.profile {
            stats.idle_routes += u64::from(send_layout.total == 0 && recv_layout.total == 0);
        }
        let send = Partition::new(&data[..], send_layout.counts, send_layout.offsets);
        let mut recv = PartitionMut::new(
            &mut received[..],
            &recv_layout.counts[..],
            &recv_layout.offsets[..],
        );
        timings::exchange!(
            self.timings,
            ALL_TO_ALL,
            comm,
            all_to_all_varcount_into,
            immediate_all_to_all_varcount_into,
            &send,
            &mut recv
        );
        Ok(self.timings.unpack(|| recv_layout.unpack(&received)))
    }

    fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
        let (size, rank) = (self.size(), self.rank());
        let comm = &self.comm;
        let (header, mut headers) = self
            .timings
            .pack(|| Ok(((local.len() as u64).to_le_bytes(), vec![0_u8; 8 * size])))?;
        timings::exchange!(
            self.timings,
            ALL_GATHER,
            comm,
            all_gather_into,
            immediate_all_gather_into,
            &header[..],
            &mut headers[..]
        );
        let (layout, mut data) = self.timings.pack(|| {
            let layout = Layout::new(&headers)?;
            let data = layout.buffer();
            Ok((layout, data))
        })?;
        // #103. All ranks agree on an empty exchange after the header pass.
        if layout.total == 0 {
            return Ok(self.timings.unpack(|| vec![Vec::new(); size]));
        }
        if layout.counts[rank] as usize != local.len() {
            return Err("MPI rank length disagreement".into());
        }
        let mut recv = PartitionMut::new(&mut data[..], &layout.counts[..], &layout.offsets[..]);
        let idle = [0_u8];
        let local = if local.is_empty() { &idle[..0] } else { local };
        timings::exchange!(
            self.timings,
            ALL_GATHER,
            comm,
            all_gather_varcount_into,
            immediate_all_gather_varcount_into,
            local,
            &mut recv
        );
        Ok(self.timings.unpack(|| layout.unpack(&data)))
    }
}

/// Run a solver entry point once. A failed peer terminates the whole group.
pub fn run(threaded: bool, solve: impl FnOnce(&mut dyn Exchange) -> Result<()>) -> ExitCode {
    let startup =
        (std::env::var("NERDSS_MPI_STARTUP").as_deref() == Ok("1")).then(std::time::Instant::now);
    let initialized = if threaded {
        mpi::initialize_with_threading(Threading::Funneled)
    } else {
        mpi::initialize().map(|universe| (universe, Threading::Single))
    };
    let Some((universe, provided)) = initialized else {
        eprintln!("rsmpi requires ownership of MPI initialization");
        return ExitCode::FAILURE;
    };
    let mut world = World {
        comm: universe.world(),
        timings: Timings::new(),
    };
    if threaded && provided < Threading::Funneled {
        eprintln!("hybrid execution requires MPI_THREAD_FUNNELED");
        world.comm.abort(1);
    }
    // The driver compares only rank zero with its launcher on the same host.
    let solving = startup.map(|start| {
        let elapsed = start.elapsed().as_nanos();
        let ready = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        eprintln!("mpi_startup {rank} {ready} {elapsed}", rank = world.rank());
        std::time::Instant::now()
    });
    if let Err(message) = solve(&mut world) {
        eprintln!("rank {}: {message}", world.rank());
        world.comm.abort(1);
    }
    if let Some(start) = solving {
        eprintln!(
            "mpi_solve {rank} {}",
            start.elapsed().as_nanos(),
            rank = world.rank()
        );
    }
    world.timings.report(world.rank());
    ExitCode::SUCCESS
}
