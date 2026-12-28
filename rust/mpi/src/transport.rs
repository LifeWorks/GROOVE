//! Main-thread Open MPI 4 and 5 binding. Each operation completes before returning.
//! The optional exchange profiler times request initiation and completion separately.
use nerdss_rs::distributed::{Exchange, ExchangeProfile};
use std::{
    ffi::{c_char, c_int, c_void},
    marker::PhantomData,
    ptr,
    rc::Rc,
    time::Instant,
};

type Handle = *mut c_void;
type Result<T> = std::result::Result<T, String>;

unsafe extern "C" {
    static ompi_mpi_comm_world: u8;
    static ompi_mpi_byte: u8;
    fn MPI_Init(argc: *mut c_int, argv: *mut *mut *mut c_char) -> c_int;
    fn MPI_Init_thread(
        argc: *mut c_int,
        argv: *mut *mut *mut c_char,
        required: c_int,
        provided: *mut c_int,
    ) -> c_int;
    fn MPI_Bcast(data: *mut c_void, n: c_int, datatype: Handle, root: c_int, comm: Handle)
        -> c_int;
    fn MPI_Wait(request: *mut Handle, status: *mut c_void) -> c_int;
    fn MPI_Finalize() -> c_int;
    fn MPI_Comm_size(comm: Handle, size: *mut c_int) -> c_int;
    fn MPI_Comm_rank(comm: Handle, rank: *mut c_int) -> c_int;
    fn MPI_Abort(comm: Handle, code: c_int) -> c_int;
    fn MPI_Scatter(
        send: *const c_void,
        n: c_int,
        stype: Handle,
        recv: *mut c_void,
        m: c_int,
        rtype: Handle,
        root: c_int,
        comm: Handle,
    ) -> c_int;
    fn MPI_Scatterv(
        send: *const c_void,
        counts: *const c_int,
        offsets: *const c_int,
        stype: Handle,
        recv: *mut c_void,
        m: c_int,
        rtype: Handle,
        root: c_int,
        comm: Handle,
    ) -> c_int;
    fn MPI_Gather(
        send: *const c_void,
        n: c_int,
        stype: Handle,
        recv: *mut c_void,
        m: c_int,
        rtype: Handle,
        root: c_int,
        comm: Handle,
    ) -> c_int;
    fn MPI_Gatherv(
        send: *const c_void,
        n: c_int,
        stype: Handle,
        recv: *mut c_void,
        counts: *const c_int,
        offsets: *const c_int,
        rtype: Handle,
        root: c_int,
        comm: Handle,
    ) -> c_int;
    fn MPI_Allgather(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        per_rank: c_int,
        recv_type: Handle,
        comm: Handle,
    ) -> c_int;
    fn MPI_Iallgather(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        per_rank: c_int,
        recv_type: Handle,
        comm: Handle,
        request: *mut Handle,
    ) -> c_int;
    fn MPI_Alltoall(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        per_rank: c_int,
        recv_type: Handle,
        comm: Handle,
    ) -> c_int;
    fn MPI_Ialltoall(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        per_rank: c_int,
        recv_type: Handle,
        comm: Handle,
        request: *mut Handle,
    ) -> c_int;
    fn MPI_Alltoallv(
        send: *const c_void,
        counts: *const c_int,
        displacements: *const c_int,
        send_type: Handle,
        recv: *mut c_void,
        sizes: *const c_int,
        offsets: *const c_int,
        recv_type: Handle,
        comm: Handle,
    ) -> c_int;
    fn MPI_Ialltoallv(
        send: *const c_void,
        counts: *const c_int,
        displacements: *const c_int,
        send_type: Handle,
        recv: *mut c_void,
        sizes: *const c_int,
        offsets: *const c_int,
        recv_type: Handle,
        comm: Handle,
        request: *mut Handle,
    ) -> c_int;
    fn MPI_Allgatherv(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        counts: *const c_int,
        displacements: *const c_int,
        recv_type: Handle,
        comm: Handle,
    ) -> c_int;
    fn MPI_Iallgatherv(
        send: *const c_void,
        n: c_int,
        send_type: Handle,
        recv: *mut c_void,
        counts: *const c_int,
        displacements: *const c_int,
        recv_type: Handle,
        comm: Handle,
        request: *mut Handle,
    ) -> c_int;
}

// The handles are opaque addresses. Never read the declared byte or
// dereference either pointer on the Rust side.
fn world() -> Handle {
    ptr::addr_of!(ompi_mpi_comm_world).cast_mut().cast()
}
fn byte() -> Handle {
    ptr::addr_of!(ompi_mpi_byte).cast_mut().cast()
}

fn check(code: c_int) -> Result<()> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!("MPI error {code}"))
    }
}

#[derive(Default)]
struct Collective {
    calls: u64,
    nanos: u128,
}

// Keep counts, ordering, communicator and data identical in both modes.
macro_rules! initiate {
    ($request:expr, $blocking:ident, $post:ident, $($arg:expr),+ $(,)?) => {
        match $request {
            Some(request) => $post($($arg),+, request),
            None => $blocking($($arg),+),
        }
    };
}

pub struct World {
    profile: Option<ExchangeProfile>,
    timings: Option<[Collective; 5]>,
    rank: usize,
    size: usize,
    _main_thread: PhantomData<Rc<()>>,
}

fn layout(lengths: &[[u8; 8]]) -> Result<(Vec<c_int>, Vec<c_int>, usize)> {
    let mut total = 0i32;
    let mut sizes = Vec::with_capacity(lengths.len());
    let mut offsets = Vec::with_capacity(lengths.len());
    for &bytes in lengths {
        let n = c_int::try_from(u64::from_le_bytes(bytes))
            .map_err(|_| "rank message exceeds MPI count")?;
        sizes.push(n);
        offsets.push(total);
        total = total
            .checked_add(n)
            .ok_or("combined messages exceed MPI displacement")?;
    }
    Ok((sizes, offsets, total as usize))
}

fn pack(outgoing: Vec<Vec<u8>>, sent: usize) -> Result<Vec<u8>> {
    let mut pieces = outgoing.into_iter();
    let mut send = pieces.next().ok_or("missing MPI rank")?;
    send.try_reserve_exact(sent.max(1) - send.len())
        .map_err(|e| e.to_string())?;
    for part in pieces {
        send.extend_from_slice(&part);
    }
    if send.is_empty() {
        send.push(0);
    }
    Ok(send)
}
fn buffer(received: usize) -> Result<Vec<u8>> {
    let mut recv = Vec::new();
    recv.try_reserve_exact(received.max(1))
        .map_err(|e| e.to_string())?;
    recv.resize(received.max(1), 0u8);
    Ok(recv)
}
impl World {
    // With profiling disabled the same blocking operation runs as before.
    fn exchange(
        &mut self,
        kind: usize,
        issue: impl FnOnce(Option<*mut Handle>) -> c_int,
    ) -> Result<()> {
        let Some(profile) = &mut self.profile else {
            return self.timed(kind, || check(issue(None)));
        };
        let mut request = ptr::null_mut();
        let start = Instant::now();
        check(issue(Some(&mut request)))?;
        let posted = Instant::now();
        // SAFETY: Complete this collective on its initiating thread before
        // returning to the caller. Open MPI 4 and 5 define MPI_STATUS_IGNORE as null.
        check(unsafe { MPI_Wait(&mut request, ptr::null_mut()) })?;
        let done = Instant::now();
        if kind == 2 {
            profile.alltoall_calls += 1;
        } else {
            profile.allgather_calls += 1;
        }
        profile.post_ns += (posted - start).as_nanos();
        profile.wait_ns += (done - posted).as_nanos();
        if let Some(stats) = &mut self.timings {
            stats[kind].calls += 1;
            stats[kind].nanos += (done - start).as_nanos();
        }
        Ok(())
    }

    fn local<T>(
        &mut self,
        counter: fn(&mut ExchangeProfile) -> &mut u128,
        work: impl FnOnce() -> T,
    ) -> T {
        let Some(profile) = &mut self.profile else {
            return work();
        };
        let start = Instant::now();
        let result = work();
        *counter(profile) += start.elapsed().as_nanos();
        result
    }

    fn timed(&mut self, kind: usize, operation: impl FnOnce() -> Result<()>) -> Result<()> {
        let Some(stats) = &mut self.timings else {
            return operation();
        };
        let start = Instant::now();
        let result = operation();
        stats[kind].nanos += start.elapsed().as_nanos();
        stats[kind].calls += 1;
        result
    }
}
impl Exchange for World {
    fn begin_exchange_profile(&mut self) -> Result<()> {
        if self.profile.is_some() {
            return Err("exchange profiling interval already started".into());
        }
        self.profile = Some(ExchangeProfile::default());
        Ok(())
    }
    fn finish_exchange_profile(&mut self) -> Result<ExchangeProfile> {
        self.profile
            .take()
            .ok_or_else(|| "no active exchange profiling interval".into())
    }
    fn rank(&self) -> usize {
        self.rank
    }
    fn size(&self) -> usize {
        self.size
    }
    fn broadcast_from(&mut self, root: usize, mut packet: Vec<u8>) -> Result<Vec<u8>> {
        if root >= self.size || (self.rank != root && !packet.is_empty()) {
            return Err("invalid broadcast producer".into());
        }
        let mut length = (packet.len() as u64).to_le_bytes();
        self.timed(4, || {
            // SAFETY: All ranks participate with the agreed root and a live
            // eight-byte length buffer on the initializing thread.
            check(unsafe {
                MPI_Bcast(
                    length.as_mut_ptr().cast(),
                    8,
                    byte(),
                    root as c_int,
                    world(),
                )
            })
        })?;
        let n =
            c_int::try_from(u64::from_le_bytes(length)).map_err(|_| "invalid broadcast size")?;
        if n != 0 {
            if self.rank != root {
                packet = buffer(n as usize)?;
            }
            self.timed(4, || {
                // SAFETY: Source and all destinations have exactly n bytes.
                check(unsafe {
                    MPI_Bcast(
                        packet.as_mut_ptr().cast(),
                        n,
                        byte(),
                        root as c_int,
                        world(),
                    )
                })
            })?;
        }
        Ok(packet)
    }
    fn scatter_from(&mut self, root: usize, tasks: Vec<Vec<u8>>) -> Result<Vec<u8>> {
        if root >= self.size || tasks.len() != if self.rank == root { self.size } else { 0 } {
            return Err("only the designated producer supplies work packets".into());
        }
        let lengths: Vec<_> = tasks
            .iter()
            .map(|v| (v.len() as u64).to_le_bytes())
            .collect();
        let (counts, offsets, total) = layout(&lengths)?;
        let mut length = [0u8; 8];
        self.timed(0, || {
            // SAFETY: Root supplies one eight-byte length per rank. Non-root
            // send arguments are ignored by MPI. Every rank receives eight bytes.
            check(unsafe {
                MPI_Scatter(
                    lengths.as_ptr().cast(),
                    8,
                    byte(),
                    length.as_mut_ptr().cast(),
                    8,
                    byte(),
                    root as c_int,
                    world(),
                )
            })
        })?;
        let n = c_int::try_from(u64::from_le_bytes(length)).map_err(|_| "invalid work size")?;
        let mut packet = buffer(n as usize)?;
        let mut send = Vec::new();
        if self.rank == root {
            send = pack(tasks, total)?;
        }
        self.timed(0, || {
            // SAFETY: Checked displacements cover the concatenated root buffer.
            // The preceding scatter gave each destination its exact byte count.
            check(unsafe {
                MPI_Scatterv(
                    send.as_ptr().cast(),
                    counts.as_ptr(),
                    offsets.as_ptr(),
                    byte(),
                    packet.as_mut_ptr().cast(),
                    n,
                    byte(),
                    root as c_int,
                    world(),
                )
            })
        })?;
        packet.truncate(n as usize);
        Ok(packet)
    }
    fn collect_work(&mut self, mut reply: Vec<u8>) -> Result<Vec<Vec<u8>>> {
        let length = (reply.len() as u64).to_le_bytes();
        let n = c_int::try_from(reply.len()).map_err(|_| "rank message exceeds MPI count")?;
        let mut lengths = vec![[0u8; 8]; if self.rank == 0 { self.size } else { 0 }];
        self.timed(1, || {
            // SAFETY: Each rank sends eight bytes. Only root needs receive storage.
            check(unsafe {
                MPI_Gather(
                    length.as_ptr().cast(),
                    8,
                    byte(),
                    lengths.as_mut_ptr().cast(),
                    8,
                    byte(),
                    0,
                    world(),
                )
            })
        })?;
        let (counts, offsets, total) = layout(&lengths)?;
        let mut received = buffer(total)?;
        if reply.is_empty() {
            reply.push(0);
        }
        self.timed(1, || {
            // SAFETY: Counts match the gathered lengths. Root offsets and total
            // were checked by layout. Empty messages have live dummy storage.
            check(unsafe {
                MPI_Gatherv(
                    reply.as_ptr().cast(),
                    n,
                    byte(),
                    received.as_mut_ptr().cast(),
                    counts.as_ptr(),
                    offsets.as_ptr(),
                    byte(),
                    0,
                    world(),
                )
            })
        })?;
        Ok(counts
            .iter()
            .zip(offsets)
            .map(|(&n, start)| received[start as usize..(start + n) as usize].to_vec())
            .collect())
    }
    fn route(&mut self, outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
        if outgoing.len() != self.size {
            return Err("expected one payload per rank".into());
        }
        let size = self.size;
        let (lengths, send_counts, send_offsets, sent, mut incoming) = self.local(
            |p| &mut p.pack_ns,
            || -> Result<_> {
                let lengths: Vec<_> = outgoing
                    .iter()
                    .map(|v| (v.len() as u64).to_le_bytes())
                    .collect();
                let (send_counts, send_offsets, sent) = layout(&lengths)?;
                Ok((
                    lengths,
                    send_counts,
                    send_offsets,
                    sent,
                    vec![[0u8; 8]; size],
                ))
            },
        )?;
        self.exchange(2, |request| {
            // SAFETY: Each rank exchanges one 8-byte count with each peer.
            // Both buffers have exactly size entries and do not overlap.
            unsafe {
                initiate!(
                    request,
                    MPI_Alltoall,
                    MPI_Ialltoall,
                    lengths.as_ptr().cast(),
                    8,
                    byte(),
                    incoming.as_mut_ptr().cast(),
                    8,
                    byte(),
                    world(),
                )
            }
        })?;
        let (recv_counts, recv_offsets, received, send, mut recv) = self.local(
            |p| &mut p.pack_ns,
            || -> Result<_> {
                let (recv_counts, recv_offsets, received) = layout(&incoming)?;
                let send = pack(outgoing, sent)?;
                Ok((recv_counts, recv_offsets, received, send, buffer(received)?))
            },
        )?;
        if let Some(profile) = &mut self.profile {
            profile.idle_routes += u64::from(sent == 0 && received == 0);
        }
        self.exchange(2, |request| {
            // SAFETY: The prefix sums are checked by layout for both buffers.
            // The preceding all-to-all matched each sender count to its receiver.
            // Dummy bytes provide live pointers even for entirely idle ranks.
            unsafe {
                initiate!(
                    request,
                    MPI_Alltoallv,
                    MPI_Ialltoallv,
                    send.as_ptr().cast(),
                    send_counts.as_ptr(),
                    send_offsets.as_ptr(),
                    byte(),
                    recv.as_mut_ptr().cast(),
                    recv_counts.as_ptr(),
                    recv_offsets.as_ptr(),
                    byte(),
                    world(),
                )
            }
        })?;
        self.local(
            |p| &mut p.unpack_ns,
            || {
                // Workers receive a single packet from rank zero. Move the
                // backing buffer directly when the other messages are empty.
                if received != 0 && recv_counts[0] as usize == received {
                    let mut messages = vec![vec![]; size];
                    messages[0] = recv;
                    return Ok(messages);
                }
                Ok(recv_counts
                    .iter()
                    .zip(recv_offsets)
                    .map(|(&n, start)| recv[start as usize..(start + n) as usize].to_vec())
                    .collect())
            },
        )
    }
    fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
        let (size, rank) = (self.size, self.rank);
        let (length, mut lengths) = self.local(
            |p| &mut p.pack_ns,
            || ((local.len() as u64).to_le_bytes(), vec![[0u8; 8]; size]),
        );
        self.exchange(3, |request| {
            // SAFETY: Initialized on this thread. Each of size ranks writes
            // eight bytes into a distinct part of lengths during this call.
            unsafe {
                initiate!(
                    request,
                    MPI_Allgather,
                    MPI_Iallgather,
                    length.as_ptr().cast(),
                    8,
                    byte(),
                    lengths.as_mut_ptr().cast(),
                    8,
                    byte(),
                    world(),
                )
            }
        })?;
        let (sizes, offsets, total, mut data) = self.local(
            |p| &mut p.pack_ns,
            || -> Result<_> {
                let (sizes, offsets, total) = layout(&lengths)?;
                let mut data = Vec::new();
                data.try_reserve_exact(total).map_err(|e| e.to_string())?;
                data.resize(total, 0u8);
                Ok((sizes, offsets, total, data))
            },
        )?;
        // Every rank already completed the same length exchange. Open MPI
        // 4.1 rejects the redundant all-empty payload collective (#103).
        if total == 0 {
            return self.local(|p| &mut p.unpack_ns, || Ok(vec![Vec::new(); size]));
        }
        let count = sizes[rank];
        if count as usize != local.len() {
            return Err("MPI rank length disagreement".into());
        }
        self.exchange(3, |request| {
            // SAFETY: layout checked all counts and offsets, including their
            // sum. Both slices live until this collective returns. Local data
            // does not alias the destination and MPI_BYTE has extent one.
            unsafe {
                initiate!(
                    request,
                    MPI_Allgatherv,
                    MPI_Iallgatherv,
                    local.as_ptr().cast(),
                    count,
                    byte(),
                    data.as_mut_ptr().cast(),
                    sizes.as_ptr(),
                    offsets.as_ptr(),
                    byte(),
                    world(),
                )
            }
        })?;
        self.local(
            |p| &mut p.unpack_ns,
            || {
                Ok(sizes
                    .iter()
                    .zip(offsets)
                    .map(|(&n, start)| data[start as usize..(start + n) as usize].to_vec())
                    .collect())
            },
        )
    }
}

fn abort(message: &str) -> ! {
    eprintln!("nerdss-rs-mpi: {message}");
    // SAFETY: Called only after successful initialization and before
    // finalization. No outstanding asynchronous requests exist.
    unsafe {
        MPI_Abort(world(), 1);
    }
    std::process::abort()
}

/// Called once from main. The handle cannot escape or move to another thread.
pub fn run(threaded: bool, f: impl FnOnce(&mut World) -> Result<()>) -> Result<()> {
    let startup =
        (std::env::var("NERDSS_MPI_STARTUP").as_deref() == Ok("1")).then(std::time::Instant::now);
    if threaded {
        // Open MPI 4 and 5 define MPI_THREAD_FUNNELED as 1. Only
        // the initializing thread may call MPI at this support level.
        const FUNNELED: c_int = 1;
        let mut provided = 0;
        // SAFETY: Initialization is called once before creating any pool.
        // Open MPI accepts null argc/argv and provided is writable.
        check(unsafe {
            MPI_Init_thread(ptr::null_mut(), ptr::null_mut(), FUNNELED, &mut provided)
        })?;
        if provided < FUNNELED {
            abort("hybrid execution requires MPI_THREAD_FUNNELED");
        }
    } else {
        // SAFETY: Open MPI accepts null argc/argv. This binary owns the
        // process-wide MPI lifetime and enters this function once.
        check(unsafe { MPI_Init(ptr::null_mut(), ptr::null_mut()) })?;
    }
    let mut size = 0;
    let mut rank = 0;
    // SAFETY: Both outputs point at initialized writable C integers.
    let setup = unsafe {
        check(MPI_Comm_size(world(), &mut size))
            .and_then(|_| check(MPI_Comm_rank(world(), &mut rank)))
    };
    if let Err(e) = setup {
        abort(&e)
    }
    if rank < 0 || rank >= size {
        abort("invalid MPI rank");
    }
    let mut team = World {
        profile: None,
        timings: (std::env::var("NERDSS_MPI_PROFILE").as_deref() == Ok("1")).then(Default::default),
        size: size as usize,
        rank: rank as usize,
        _main_thread: PhantomData,
    };
    // The driver compares only rank zero with its launcher on the same host.
    let solving = startup.map(|start| {
        let elapsed = start.elapsed().as_nanos();
        let ready = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        eprintln!("mpi_startup {rank} {ready} {elapsed}");
        std::time::Instant::now()
    });
    if let Err(e) = f(&mut team) {
        abort(&format!("rank {rank}: {e}"));
    }
    if let Some(start) = solving {
        eprintln!("mpi_solve {rank} {}", start.elapsed().as_nanos());
    }
    if let Some(stats) = team.timings {
        for (name, s) in ["scatter", "gather", "alltoall", "allgather", "broadcast"]
            .into_iter()
            .zip(stats)
        {
            eprintln!("collective_profile {rank} {name} {} {}", s.calls, s.nanos);
        }
    }
    // SAFETY: No communicator escapes the callback. All operations were
    // completed before returning to the initializing thread.
    check(unsafe { MPI_Finalize() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_work_keeps_rank_order_and_live_empty_buffers() {
        assert_eq!(
            pack(vec![vec![], vec![1, 2], vec![], vec![3]], 3).unwrap(),
            [1, 2, 3]
        );
        assert_eq!(pack(vec![vec![], vec![]], 0).unwrap(), [0]);
        assert_eq!(buffer(0).unwrap(), [0]);
        assert!(pack(vec![], 0).is_err());
    }

    #[test]
    fn nonuniform_lengths_and_overflow() {
        let lengths = [0u64, 15, 4].map(u64::to_le_bytes);
        assert_eq!(
            layout(&lengths).unwrap(),
            (vec![0, 15, 4], vec![0, 0, 15], 19)
        );
        assert!(layout(&[u64::MAX.to_le_bytes()]).is_err());
        assert!(layout(&[i32::MAX as u64, 1].map(u64::to_le_bytes)).is_err());
    }
}
